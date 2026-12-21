//! Porta `ObjectStore` (ADR 0024; ADR 0026, item 8): objetos imutáveis com retenção
//! COMPLIANCE, retenção legal e hash com o algoritmo identificado (ADR 0042).
//!
//! Só tipos e a interface: os adaptadores (`SeaweedFS` na F08; S3, GCS, Azure Blob e Ceph
//! RGW depois) ficam em `infra` e passam todos pelo mesmo teste de contrato
//! (`infra::object_store::contract`, seção 3.1 do plano do M0).

use std::fmt;
use std::future::Future;
use std::time::{SystemTime, UNIX_EPOCH};

/// Tamanho máximo de uma chave de objeto, em bytes (limite do S3).
pub const MAX_KEY_BYTES: usize = 1024;

/// Chave de objeto: 1 a 1024 bytes de `[A-Za-z0-9._-]` separados por `/`, sem segmento
/// vazio, `.` ou `..` (nada de caminho relativo nem de caractere que mude a assinatura).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ObjectKey(String);

impl ObjectKey {
    /// Valida a chave.
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::InvalidArgument`] fora do formato.
    pub fn new(key: &str) -> Result<Self, ObjectStoreError> {
        let valido = !key.is_empty()
            && key.len() <= MAX_KEY_BYTES
            && key.split('/').all(|seg| {
                !seg.is_empty()
                    && seg != "."
                    && seg != ".."
                    && seg
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            });
        if valido {
            Ok(Self(key.to_owned()))
        } else {
            Err(ObjectStoreError::InvalidArgument("chave de objeto".into()))
        }
    }

    /// A chave como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Identificador de versão devolvido pelo armazenamento (opaco; 1 a 128 bytes de
/// `[A-Za-z0-9._-]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VersionId(String);

impl VersionId {
    /// Valida o identificador.
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::InvalidArgument`] fora do formato.
    pub fn new(id: &str) -> Result<Self, ObjectStoreError> {
        if !id.is_empty()
            && id.len() <= 128
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            Ok(Self(id.to_owned()))
        } else {
            Err(ObjectStoreError::InvalidArgument(
                "identificador de versão".into(),
            ))
        }
    }

    /// O identificador como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VersionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Instante em UTC com precisão de segundo (a do Object Lock).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UtcTime(i64);

impl UtcTime {
    /// Segundos desde 1970-01-01T00:00:00Z.
    #[must_use]
    pub const fn from_unix(secs: i64) -> Self {
        Self(secs)
    }

    /// Agora, pelo relógio do sistema.
    ///
    /// # Panics
    ///
    /// Se o relógio estiver antes de 1970 ou depois do ano 292 bilhões.
    #[must_use]
    pub fn now() -> Self {
        let d = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("relógio do sistema antes de 1970");
        Self(i64::try_from(d.as_secs()).expect("relógio do sistema fora do intervalo"))
    }

    /// Segundos desde 1970-01-01T00:00:00Z.
    #[must_use]
    pub const fn unix(self) -> i64 {
        self.0
    }

    /// Soma segundos (satura nos extremos).
    #[must_use]
    pub const fn plus_secs(self, secs: i64) -> Self {
        Self(self.0.saturating_add(secs))
    }

    /// `AAAA-MM-DDTHH:MM:SSZ`.
    #[must_use]
    pub fn to_rfc3339(self) -> String {
        let dias = self.0.div_euclid(86_400);
        let resto = self.0.rem_euclid(86_400);
        let (a, m, d) = civil_from_days(dias);
        format!(
            "{a:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
            resto / 3600,
            resto % 3600 / 60,
            resto % 60
        )
    }

    /// `AAAAMMDDTHHMMSSZ` (formato do `SigV4`).
    #[must_use]
    pub fn to_basic(self) -> String {
        let s = self.to_rfc3339();
        s.chars().filter(|c| *c != '-' && *c != ':').collect()
    }

    /// Lê `AAAA-MM-DDTHH:MM:SS[.fração]Z` (a fração é descartada; só UTC).
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::Protocol`] fora do formato.
    pub fn parse_rfc3339(texto: &str) -> Result<Self, ObjectStoreError> {
        let erro = || ObjectStoreError::Protocol(format!("data fora do formato: {texto:.40}"));
        let s = texto;
        let b = s.as_bytes();
        if b.len() < 20 || !s.is_ascii() || !s.ends_with('Z') {
            return Err(erro());
        }
        let num = |i: usize, n: usize| -> Result<i64, ObjectStoreError> {
            let t = &s[i..i + n];
            if t.bytes().all(|c| c.is_ascii_digit()) {
                t.parse().map_err(|_| erro())
            } else {
                Err(erro())
            }
        };
        if b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
            return Err(erro());
        }
        let frac = &s[19..s.len() - 1];
        if !(frac.is_empty()
            || (frac.len() > 1
                && frac.starts_with('.')
                && frac[1..].bytes().all(|c| c.is_ascii_digit())))
        {
            return Err(erro());
        }
        let (ano, mes, dia) = (num(0, 4)?, num(5, 2)?, num(8, 2)?);
        let (hora, min, seg) = (num(11, 2)?, num(14, 2)?, num(17, 2)?);
        if !(1..=12).contains(&mes)
            || dia < 1
            || dia > dias_no_mes(ano, mes)
            || hora > 23
            || min > 59
            || seg > 59
        {
            return Err(erro());
        }
        Ok(Self(
            days_from_civil(ano, mes, dia) * 86_400 + hora * 3600 + min * 60 + seg,
        ))
    }
}

fn dias_no_mes(a: i64, m: i64) -> i64 {
    match m {
        2 if (a % 4 == 0 && a % 100 != 0) || a % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

// Algoritmos de H. Hinnant ("chrono-Compatible Low-Level Date Algorithms").
fn days_from_civil(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    (a, m, d)
}

/// Modo de retenção. Só COMPLIANCE: o modo *governance* aceita *bypass* e não serve
/// para documento arquivístico (ADR 0026, item 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetentionMode {
    /// Ninguém reduz nem remove a retenção antes do vencimento.
    Compliance,
}

/// Retenção de uma versão.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    /// Modo.
    pub mode: RetentionMode,
    /// Data até a qual a versão não pode ser apagada.
    pub until: UtcTime,
}

/// Hash do conteúdo com o identificador do algoritmo (ADR 0042), como gravado nos
/// metadados do objeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentHash {
    /// Identificador do algoritmo (ADR 0044), por exemplo `sha-256`.
    pub alg: String,
    /// Valor em hexadecimal minúsculo.
    pub hex: String,
}

/// Resultado de uma gravação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredObject {
    /// Versão criada.
    pub version: VersionId,
    /// Hash gravado com a versão.
    pub hash: ContentHash,
}

/// Conteúdo lido de uma versão, já conferido contra o hash gravado **nos metadados do
/// próprio armazenamento**. Isso detecta corrupção, não troca feita por quem controla o
/// armazenamento: quem chama compara `hash` com o valor guardado no banco ou no
/// `AuditEvent` (F09).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectContent {
    /// Bytes.
    pub bytes: Vec<u8>,
    /// Hash dos metadados, que confere com `bytes`.
    pub hash: ContentHash,
}

/// Erro da porta.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ObjectStoreError {
    /// Argumento recusado antes de ir ao armazenamento, ou pelo armazenamento (HTTP 400).
    #[error("argumento inválido: {0}")]
    InvalidArgument(String),
    /// Recusado pelo armazenamento (HTTP 403): retenção vigente, retenção legal ou
    /// permissão.
    #[error("recusado pelo armazenamento: {0}")]
    Denied(String),
    /// Objeto ou versão inexistente.
    #[error("objeto ou versão inexistente")]
    NotFound,
    /// Conteúdo lido não confere com o hash gravado.
    #[error("integridade: {0}")]
    Integrity(String),
    /// Resposta fora do protocolo esperado.
    #[error("protocolo: {0}")]
    Protocol(String),
    /// Falha de rede, de TLS ou de tempo.
    #[error("transporte: {0}")]
    Transport(String),
    /// Outro erro do armazenamento.
    #[error("armazenamento: HTTP {status} {code}")]
    Backend {
        /// Código HTTP.
        status: u16,
        /// Código de erro S3, quando houver.
        code: String,
    },
}

/// Porta de objetos. Toda gravação cria versão nova; nada é sobrescrito.
pub trait ObjectStore: Send + Sync {
    /// Grava `bytes` em `key`, com o hash SHA-256 nos metadados (`hash_alg = sha-256`) e,
    /// com `retain_until`, retenção COMPLIANCE até a data.
    fn put(
        &self,
        key: &ObjectKey,
        bytes: &[u8],
        retain_until: Option<UtcTime>,
    ) -> impl Future<Output = Result<StoredObject, ObjectStoreError>> + Send;

    /// Lê uma versão e confere o conteúdo contra o hash gravado.
    fn get(
        &self,
        key: &ObjectKey,
        version: &VersionId,
    ) -> impl Future<Output = Result<ObjectContent, ObjectStoreError>> + Send;

    /// Retenção da versão, se houver.
    fn retention(
        &self,
        key: &ObjectKey,
        version: &VersionId,
    ) -> impl Future<Output = Result<Option<Retention>, ObjectStoreError>> + Send;

    /// Estende a retenção COMPLIANCE até `until`. Data igual ou anterior à atual é
    /// recusada aqui, antes de ir ao armazenamento.
    fn extend_retention(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        until: UtcTime,
    ) -> impl Future<Output = Result<(), ObjectStoreError>> + Send;

    /// Liga ou desliga a retenção legal da versão.
    fn legal_hold(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        on: bool,
    ) -> impl Future<Output = Result<(), ObjectStoreError>> + Send;

    /// URL pré-assinada de leitura da versão, válida por `ttl_secs` (1 a 3600).
    ///
    /// # Errors
    ///
    /// [`ObjectStoreError::InvalidArgument`] para validade fora do intervalo.
    fn presigned_get(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        ttl_secs: u32,
    ) -> Result<String, ObjectStoreError>;
}

#[cfg(test)]
mod tests {
    use super::{ObjectKey, UtcTime, VersionId};

    #[test]
    fn adr_0024_chave_recusa_caminho_relativo_e_caracteres_fora_do_formato() {
        for ruim in [
            "", "/a", "a/", "a//b", "../a", "a/./b", "a b", "a?b", "é", "a%2f",
        ] {
            assert!(ObjectKey::new(ruim).is_err(), "{ruim:?}");
        }
        assert!(ObjectKey::new("org/0193/doc-1.pdf").is_ok());
        assert!(ObjectKey::new(&"a".repeat(1025)).is_err());
        assert!(VersionId::new("670ce2063c93313aa343174ac0ebbf32").is_ok());
        assert!(VersionId::new("a&b").is_err());
    }

    #[test]
    fn datas_ida_e_volta_e_formatos_recusados() {
        for (s, unix) in [
            ("1970-01-01T00:00:00Z", 0),
            ("2000-02-29T12:34:56Z", 951_827_696),
            ("2026-12-22T00:40:19Z", 1_797_900_019),
        ] {
            let t = UtcTime::parse_rfc3339(s).expect(s);
            assert_eq!(t.unix(), unix, "{s}");
            assert_eq!(t.to_rfc3339(), s);
        }
        assert_eq!(
            UtcTime::parse_rfc3339("2026-12-22T00:40:19.000Z")
                .unwrap()
                .unix(),
            1_797_900_019
        );
        assert_eq!(UtcTime::from_unix(0).to_basic(), "19700101T000000Z");
        for ruim in [
            "2026-02-29T00:00:00Z",
            "2026-12-22 00:40:19Z",
            "2026-12-22T00:40:19+00:00",
            "2026-12-22T24:00:00Z",
            "2026-12-22T00:40:19.Z",
            "+026-12-22T00:40:19Z",
        ] {
            assert!(UtcTime::parse_rfc3339(ruim).is_err(), "{ruim}");
        }
    }
}
