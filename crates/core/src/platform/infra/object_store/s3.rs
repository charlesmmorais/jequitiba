//! Adaptador S3 da porta `ObjectStore` (F08: `SeaweedFS` 4.58; serve a outros
//! armazenamentos com Object Lock compatível com S3, como o Ceph RGW). Endereçamento por
//! caminho (`https://host/bucket/chave`), TLS 1.3 com `X25519MLKEM768` pelo
//! `crates/crypto` (ADR 0044) e assinatura `SigV4` em todo pedido.

use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper_util::rt::TokioIo;
use jequitiba_crypto::Algorithm;
use jequitiba_crypto::digest::sha256;
use jequitiba_crypto::tls::Connector;

#[cfg(feature = "contrato")]
use super::contract::ContractProbe;
use super::sigv4::{
    Credentials, ToSign, UNSIGNED_PAYLOAD, canonical_query, hex, scope, sha256_hex, sign,
    uri_encode,
};
use super::xml;
use crate::platform::domain::object_store::{
    ContentHash, ObjectContent, ObjectKey, ObjectStore, ObjectStoreError, Retention, RetentionMode,
    StoredObject, UtcTime, VersionId,
};

/// Cabeçalho de metadado com o identificador do algoritmo do hash (ADR 0042).
pub const META_HASH_ALG: &str = "x-amz-meta-hash-alg";
/// Cabeçalho de metadado com o valor do hash, em hexadecimal.
pub const META_HASH: &str = "x-amz-meta-hash";

const XMLNS: &str = "http://s3.amazonaws.com/doc/2006-03-01/";

/// Configuração do adaptador.
#[derive(Clone, Debug)]
pub struct S3Config {
    /// Endereço do armazenamento (nome ou IP).
    pub host: String,
    /// Porta HTTPS.
    pub port: u16,
    /// Nome DNS esperado no certificado do servidor.
    pub server_name: String,
    /// Região do `SigV4`.
    pub region: String,
    /// Bucket, com versionamento e Object Lock ligados.
    pub bucket: String,
    /// Credencial da aplicação: permissões de Object Lock, sem *bypass governance*.
    pub credentials: Credentials,
    /// Tamanho máximo de resposta lida (bytes).
    pub max_response_bytes: usize,
    /// Tempo máximo de cada pedido.
    pub timeout: Duration,
}

/// Resposta HTTP já lida.
#[derive(Debug)]
pub struct HttpResponse {
    /// Código HTTP.
    pub status: u16,
    headers: Vec<(String, String)>,
    /// Corpo.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Primeiro valor do cabeçalho (nome sem distinção de caixa).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

struct AbortaAoSair<T>(tokio::task::JoinHandle<T>);

impl<T> Drop for AbortaAoSair<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Adaptador S3.
#[derive(Clone)]
pub struct S3ObjectStore {
    cfg: S3Config,
    tls: Connector,
}

fn valida_bucket(b: &str) -> bool {
    (3..=63).contains(&b.len())
        && b.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        && !b.starts_with('-')
        && !b.ends_with('-')
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        let idx = |sh: u32| char::from(T[((n >> sh) & 63) as usize]);
        s.push(idx(18));
        s.push(idx(12));
        s.push(if c.len() > 1 { idx(6) } else { '=' });
        s.push(if c.len() > 2 { idx(0) } else { '=' });
    }
    s
}

fn mapeia_erro(r: &HttpResponse) -> ObjectStoreError {
    let code = xml::first_text(&r.body, "Code").unwrap_or_default();
    let code: String = code.chars().take(64).collect();
    match r.status {
        400 => ObjectStoreError::InvalidArgument(code),
        403 => ObjectStoreError::Denied(code),
        404 => ObjectStoreError::NotFound,
        s => ObjectStoreError::Backend { status: s, code },
    }
}

fn exige_2xx(r: HttpResponse) -> Result<HttpResponse, ObjectStoreError> {
    if (200..300).contains(&r.status) {
        Ok(r)
    } else {
        Err(mapeia_erro(&r))
    }
}

impl S3ObjectStore {
    /// Cria o adaptador.
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::InvalidArgument`] para bucket ou região fora do formato.
    pub fn new(cfg: S3Config, tls: Connector) -> Result<Self, ObjectStoreError> {
        if !valida_bucket(&cfg.bucket) {
            return Err(ObjectStoreError::InvalidArgument("bucket".into()));
        }
        if cfg.region.is_empty()
            || !cfg
                .region
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err(ObjectStoreError::InvalidArgument("região".into()));
        }
        Ok(Self { cfg, tls })
    }

    fn host_header(&self) -> String {
        if self.cfg.port == 443 {
            self.cfg.host.clone()
        } else {
            format!("{}:{}", self.cfg.host, self.cfg.port)
        }
    }

    fn uri(&self, key: Option<&ObjectKey>) -> String {
        match key {
            Some(k) => format!("/{}/{}", self.cfg.bucket, uri_encode(k.as_str(), true)),
            None => format!("/{}", self.cfg.bucket),
        }
    }

    /// Pedido assinado arbitrário, só para testes (feature `contrato`): com ele se manda
    /// qualquer verbo com a credencial da aplicação, fora da autorização e da auditoria.
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::Transport`] para falha de rede, TLS ou tempo.
    #[cfg(feature = "contrato")]
    pub async fn request(
        &self,
        method: &str,
        key: Option<&ObjectKey>,
        query: &[(String, String)],
        extra_headers: &[(String, String)],
        body: Vec<u8>,
    ) -> Result<HttpResponse, ObjectStoreError> {
        self.signed(method, key, query, extra_headers, body).await
    }

    /// Envia um pedido assinado. `query` sem codificar; `headers` em minúsculas.
    async fn signed(
        &self,
        method: &str,
        key: Option<&ObjectKey>,
        query: &[(String, String)],
        extra_headers: &[(String, String)],
        body: Vec<u8>,
    ) -> Result<HttpResponse, ObjectStoreError> {
        let now = UtcTime::now();
        let payload_hash = sha256_hex(&body);
        let mut headers: Vec<(String, String)> = vec![
            ("host".into(), self.host_header()),
            ("x-amz-content-sha256".into(), payload_hash.clone()),
            ("x-amz-date".into(), now.to_basic()),
        ];
        headers.extend(extra_headers.iter().cloned());
        let uri = self.uri(key);
        let (signed, sig) = sign(
            &ToSign {
                method,
                canonical_uri: &uri,
                query,
                headers: &headers,
                payload_hash: &payload_hash,
                time: now,
                region: &self.cfg.region,
            },
            &self.cfg.credentials,
        );
        let auth = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={signed}, Signature={sig}",
            self.cfg.credentials.access_key,
            scope(now, &self.cfg.region)
        );
        let q = canonical_query(query);
        let target = if q.is_empty() {
            uri
        } else {
            format!("{uri}?{q}")
        };
        let mut b = hyper::Request::builder().method(method).uri(target);
        for (k, v) in &headers {
            b = b.header(k.as_str(), v.as_str());
        }
        b = b.header("authorization", auth);
        if !body.is_empty() || method == "PUT" {
            b = b.header("content-length", body.len().to_string());
        }
        let req = b
            .body(Full::new(Bytes::from(body)))
            .map_err(|e| ObjectStoreError::InvalidArgument(e.to_string()))?;
        self.send(req).await
    }

    /// Lê uma URL (sem assinatura) no mesmo servidor: serve à URL pré-assinada.
    #[cfg(feature = "contrato")]
    async fn fetch_unsigned(&self, url: &str) -> Result<HttpResponse, ObjectStoreError> {
        let prefixo = format!("https://{}/", self.host_header());
        let caminho = url
            .strip_prefix(&prefixo)
            .ok_or_else(|| ObjectStoreError::InvalidArgument("URL de outro servidor".into()))?;
        let req = hyper::Request::builder()
            .method("GET")
            .uri(format!("/{caminho}"))
            .header("host", self.host_header())
            .body(Full::new(Bytes::new()))
            .map_err(|e| ObjectStoreError::InvalidArgument(e.to_string()))?;
        self.send(req).await
    }

    async fn send(
        &self,
        req: hyper::Request<Full<Bytes>>,
    ) -> Result<HttpResponse, ObjectStoreError> {
        let t = |e: &dyn std::fmt::Display| ObjectStoreError::Transport(e.to_string());
        let fut = async {
            let stream = self
                .tls
                .connect(&self.cfg.host, self.cfg.port, &self.cfg.server_name)
                .await
                .map_err(|e| t(&e))?;
            let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
                .await
                .map_err(|e| t(&e))?;
            // Aborta a tarefa da conexão em qualquer saída, inclusive no tempo esgotado.
            let _conexao = AbortaAoSair(tokio::spawn(conn));
            let resp = sender.send_request(req).await.map_err(|e| t(&e))?;
            let status = resp.status().as_u16();
            let headers = resp
                .headers()
                .iter()
                .filter_map(|(k, v)| Some((k.as_str().to_owned(), v.to_str().ok()?.to_owned())))
                .collect();
            let body = Limited::new(resp.into_body(), self.cfg.max_response_bytes)
                .collect()
                .await
                .map_err(|e| t(&e))?
                .to_bytes()
                .to_vec();
            drop(sender);
            Ok(HttpResponse {
                status,
                headers,
                body,
            })
        };
        tokio::time::timeout(self.cfg.timeout, fut)
            .await
            .map_err(|_| ObjectStoreError::Transport("tempo esgotado".into()))?
    }

    fn version_query(version: &VersionId, sub: Option<&str>) -> Vec<(String, String)> {
        let mut q = vec![("versionId".to_owned(), version.as_str().to_owned())];
        if let Some(s) = sub {
            q.push((s.to_owned(), String::new()));
        }
        q
    }

    fn xml_body(corpo: String) -> (Vec<(String, String)>, Vec<u8>) {
        let b = corpo.into_bytes();
        let h = vec![
            ("content-type".to_owned(), "application/xml".to_owned()),
            (
                "x-amz-checksum-sha256".to_owned(),
                base64(&sha256(&b).value),
            ),
        ];
        (h, b)
    }

    /// Grava a retenção COMPLIANCE da versão sem conferir a data atual (o armazenamento
    /// decide). Uso: [`ObjectStore::extend_retention`] e o teste de contrato (CT-05).
    async fn put_retention(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        until: UtcTime,
    ) -> Result<(), ObjectStoreError> {
        let (h, b) = Self::xml_body(format!(
            "<Retention xmlns=\"{XMLNS}\"><Mode>COMPLIANCE</Mode><RetainUntilDate>{}</RetainUntilDate></Retention>",
            until.to_rfc3339()
        ));
        let q = Self::version_query(version, Some("retention"));
        exige_2xx(self.signed("PUT", Some(key), &q, &h, b).await?).map(|_| ())
    }

    /// Cria o bucket com versionamento e Object Lock (provisionamento; exige credencial
    /// administrativa, nunca a da aplicação).
    ///
    /// # Errors
    ///
    /// Os da porta.
    pub async fn create_bucket_with_object_lock(&self) -> Result<(), ObjectStoreError> {
        let h = [(
            "x-amz-bucket-object-lock-enabled".to_owned(),
            "true".to_owned(),
        )];
        exige_2xx(self.signed("PUT", None, &[], &h, Vec::new()).await?).map(|_| ())
    }
}

impl ObjectStore for S3ObjectStore {
    async fn put(
        &self,
        key: &ObjectKey,
        bytes: &[u8],
        retain_until: Option<UtcTime>,
    ) -> Result<StoredObject, ObjectStoreError> {
        let d = sha256(bytes);
        let hash = ContentHash {
            alg: d.alg.id().to_owned(),
            hex: hex(&d.value),
        };
        let mut h = vec![
            (
                "content-type".to_owned(),
                "application/octet-stream".to_owned(),
            ),
            ("x-amz-checksum-sha256".to_owned(), base64(&d.value)),
            (META_HASH_ALG.to_owned(), hash.alg.clone()),
            (META_HASH.to_owned(), hash.hex.clone()),
        ];
        if let Some(t) = retain_until {
            h.push(("x-amz-object-lock-mode".into(), "COMPLIANCE".into()));
            h.push(("x-amz-object-lock-retain-until-date".into(), t.to_rfc3339()));
        }
        let r = exige_2xx(
            self.signed("PUT", Some(key), &[], &h, bytes.to_vec())
                .await?,
        )?;
        let v = r.header("x-amz-version-id").ok_or_else(|| {
            ObjectStoreError::Protocol("sem x-amz-version-id: bucket sem versionamento".into())
        })?;
        Ok(StoredObject {
            version: VersionId::new(v)?,
            hash,
        })
    }

    async fn get(
        &self,
        key: &ObjectKey,
        version: &VersionId,
    ) -> Result<ObjectContent, ObjectStoreError> {
        let q = Self::version_query(version, None);
        let r = exige_2xx(self.signed("GET", Some(key), &q, &[], Vec::new()).await?)?;
        let alg = r
            .header(META_HASH_ALG)
            .ok_or_else(|| ObjectStoreError::Integrity("sem hash_alg nos metadados".into()))?;
        let valor = r
            .header(META_HASH)
            .ok_or_else(|| ObjectStoreError::Integrity("sem hash nos metadados".into()))?
            .to_owned();
        let alg = Algorithm::from_id_for(alg, jequitiba_crypto::Purpose::Hash)
            .map_err(|e| ObjectStoreError::Integrity(e.to_string()))?;
        let calculado = match alg {
            Algorithm::Sha256 => hex(&sha256(&r.body).value),
            outro => {
                return Err(ObjectStoreError::Integrity(format!(
                    "algoritmo de hash sem implementação: {}",
                    outro.id()
                )));
            }
        };
        if calculado != valor {
            return Err(ObjectStoreError::Integrity(
                "conteúdo não confere com o hash gravado".into(),
            ));
        }
        Ok(ObjectContent {
            bytes: r.body,
            hash: ContentHash {
                alg: alg.id().to_owned(),
                hex: valor,
            },
        })
    }

    async fn retention(
        &self,
        key: &ObjectKey,
        version: &VersionId,
    ) -> Result<Option<Retention>, ObjectStoreError> {
        let q = Self::version_query(version, Some("retention"));
        let r = self.signed("GET", Some(key), &q, &[], Vec::new()).await?;
        if r.status == 404 {
            // Sem configuração de retenção, o S3 responde 404 com código próprio.
            return match xml::first_text(&r.body, "Code").as_deref() {
                Some("NoSuchObjectLockConfiguration") => Ok(None),
                _ => Err(ObjectStoreError::NotFound),
            };
        }
        let r = exige_2xx(r)?;
        let modo = xml::first_text(&r.body, "Mode");
        let data = xml::first_text(&r.body, "RetainUntilDate");
        match (modo.as_deref(), data) {
            (Some("COMPLIANCE"), Some(d)) => Ok(Some(Retention {
                mode: RetentionMode::Compliance,
                until: UtcTime::parse_rfc3339(&d)?,
            })),
            (None, None) => Ok(None),
            (m, _) => Err(ObjectStoreError::Protocol(format!(
                "retenção fora do modo COMPLIANCE: {:.20}",
                m.unwrap_or("?")
            ))),
        }
    }

    async fn extend_retention(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        until: UtcTime,
    ) -> Result<(), ObjectStoreError> {
        if let Some(atual) = self.retention(key, version).await?
            && until <= atual.until
        {
            return Err(ObjectStoreError::InvalidArgument(
                "a retenção só pode ser estendida".into(),
            ));
        }
        self.put_retention(key, version, until).await
    }

    async fn legal_hold(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        on: bool,
    ) -> Result<(), ObjectStoreError> {
        let (h, b) = Self::xml_body(format!(
            "<LegalHold xmlns=\"{XMLNS}\"><Status>{}</Status></LegalHold>",
            if on { "ON" } else { "OFF" }
        ));
        let q = Self::version_query(version, Some("legal-hold"));
        exige_2xx(self.signed("PUT", Some(key), &q, &h, b).await?).map(|_| ())
    }

    fn presigned_get(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        ttl_secs: u32,
    ) -> Result<String, ObjectStoreError> {
        if !(1..=3600).contains(&ttl_secs) {
            return Err(ObjectStoreError::InvalidArgument(
                "validade da URL entre 1 e 3600 s".into(),
            ));
        }
        let now = UtcTime::now();
        let mut q: Vec<(String, String)> = vec![
            ("X-Amz-Algorithm".into(), "AWS4-HMAC-SHA256".into()),
            (
                "X-Amz-Credential".into(),
                format!(
                    "{}/{}",
                    self.cfg.credentials.access_key,
                    scope(now, &self.cfg.region)
                ),
            ),
            ("X-Amz-Date".into(), now.to_basic()),
            ("X-Amz-Expires".into(), ttl_secs.to_string()),
            ("X-Amz-SignedHeaders".into(), "host".into()),
            ("versionId".into(), version.as_str().to_owned()),
        ];
        let uri = self.uri(Some(key));
        let headers = [("host".to_owned(), self.host_header())];
        let (_, sig) = sign(
            &ToSign {
                method: "GET",
                canonical_uri: &uri,
                query: &q,
                headers: &headers,
                payload_hash: UNSIGNED_PAYLOAD,
                time: now,
                region: &self.cfg.region,
            },
            &self.cfg.credentials,
        );
        q.push(("X-Amz-Signature".into(), sig));
        Ok(format!(
            "https://{}{uri}?{}",
            self.host_header(),
            canonical_query(&q)
        ))
    }
}

#[cfg(feature = "contrato")]
impl ContractProbe for S3ObjectStore {
    async fn delete_current(&self, key: &ObjectKey) -> Result<Option<VersionId>, ObjectStoreError> {
        let r = exige_2xx(
            self.signed("DELETE", Some(key), &[], &[], Vec::new())
                .await?,
        )?;
        r.header("x-amz-version-id").map(VersionId::new).transpose()
    }

    async fn delete_version(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        bypass_governance: bool,
    ) -> Result<(), ObjectStoreError> {
        let h: Vec<(String, String)> = if bypass_governance {
            vec![("x-amz-bypass-governance-retention".into(), "true".into())]
        } else {
            Vec::new()
        };
        let q = Self::version_query(version, None);
        exige_2xx(self.signed("DELETE", Some(key), &q, &h, Vec::new()).await?).map(|_| ())
    }

    async fn put_retention_raw(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        until: UtcTime,
    ) -> Result<(), ObjectStoreError> {
        self.put_retention(key, version, until).await
    }

    async fn list_versions(
        &self,
        key: &ObjectKey,
    ) -> Result<Vec<(VersionId, bool)>, ObjectStoreError> {
        let q = vec![
            ("versions".to_owned(), String::new()),
            ("prefix".to_owned(), key.as_str().to_owned()),
        ];
        let r = exige_2xx(self.signed("GET", None, &q, &[], Vec::new()).await?)?;
        let s = std::str::from_utf8(&r.body)
            .map_err(|_| ObjectStoreError::Protocol("lista de versões fora de UTF-8".into()))?;
        let mut out = Vec::new();
        for (tag, marcador) in [("Version", false), ("DeleteMarker", true)] {
            for b in xml::blocks(s, tag) {
                if xml::texts(b, "Key").first().map(String::as_str) != Some(key.as_str()) {
                    continue;
                }
                let id = xml::texts(b, "VersionId")
                    .into_iter()
                    .next()
                    .ok_or_else(|| ObjectStoreError::Protocol("versão sem VersionId".into()))?;
                out.push((VersionId::new(&id)?, marcador));
            }
        }
        Ok(out)
    }

    async fn fetch_url(&self, url: &str) -> Result<Vec<u8>, ObjectStoreError> {
        exige_2xx(self.fetch_unsigned(url).await?).map(|r| r.body)
    }
}

#[cfg(test)]
mod tests {
    use super::{base64, valida_bucket};

    #[test]
    fn base64_vetores_rfc_4648() {
        for (e, s) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(e.as_bytes()), s);
        }
    }

    #[test]
    fn bucket_fora_do_formato_e_recusado() {
        assert!(valida_bucket("jequitiba-docs"));
        for ruim in ["ab", "Maiuscula", "a_b", "-a-", "a.b", &"a".repeat(64)] {
            assert!(!valida_bucket(ruim), "{ruim}");
        }
    }
}
