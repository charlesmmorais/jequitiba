//! Assinatura AWS `SigV4` para a API S3, com HMAC-SHA-256 e SHA-256 do `crates/crypto`
//! (ADR 0044). Sem SDK: a superfície usada pela porta é pequena e o SDK traria uma árvore
//! grande de dependências (regra 3 da seção 15).

use std::fmt::Write as _;

use jequitiba_crypto::digest::{hmac_sha256, sha256};

use crate::platform::domain::object_store::UtcTime;

/// Credencial S3. O segredo não aparece no `Debug`.
#[derive(Clone)]
pub struct Credentials {
    /// Identificador da chave de acesso.
    pub access_key: String,
    /// Segredo.
    pub secret_key: String,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credentials")
            .field("access_key", &self.access_key)
            .field("secret_key", &"<oculto>")
            .finish()
    }
}

/// Hash de payload não assinado (URL pré-assinada).
pub const UNSIGNED_PAYLOAD: &str = "UNSIGNED-PAYLOAD";

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter()
        .fold(String::with_capacity(b.len() * 2), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
}

/// SHA-256 em hexadecimal.
pub(crate) fn sha256_hex(b: &[u8]) -> String {
    hex(&sha256(b).value)
}

/// Codificação de URI do `SigV4`: tudo fora de `A-Za-z0-9-_.~` vira `%XX`; com
/// `keep_slash`, `/` fica.
pub(crate) fn uri_encode(s: &str, keep_slash: bool) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric()
            || matches!(b, b'-' | b'_' | b'.' | b'~')
            || (keep_slash && b == b'/')
        {
            out.push(char::from(b));
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

/// Query canônica: pares codificados e ordenados.
pub(crate) fn canonical_query(pairs: &[(String, String)]) -> String {
    let mut enc: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| (uri_encode(k, false), uri_encode(v, false)))
        .collect();
    enc.sort();
    enc.iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&")
}

/// Pedido a assinar. `headers` com nomes em minúsculas e sem duplicatas.
pub(crate) struct ToSign<'a> {
    pub method: &'a str,
    /// Caminho já codificado (`/bucket/chave`).
    pub canonical_uri: &'a str,
    pub query: &'a [(String, String)],
    pub headers: &'a [(String, String)],
    pub payload_hash: &'a str,
    pub time: UtcTime,
    pub region: &'a str,
}

/// Escopo `AAAAMMDD/região/s3/aws4_request`.
pub(crate) fn scope(time: UtcTime, region: &str) -> String {
    let basic = time.to_basic();
    format!("{}/{region}/s3/aws4_request", &basic[..8])
}

/// Devolve (cabeçalhos assinados, assinatura em hexadecimal).
pub(crate) fn sign(req: &ToSign<'_>, creds: &Credentials) -> (String, String) {
    let mut hs: Vec<(&str, String)> = req
        .headers
        .iter()
        .map(|(k, v)| {
            (
                k.as_str(),
                v.split_whitespace().collect::<Vec<_>>().join(" "),
            )
        })
        .collect();
    hs.sort_by(|a, b| a.0.cmp(b.0));
    let canonical_headers = hs.iter().fold(String::new(), |mut acc, (k, v)| {
        let _ = writeln!(acc, "{k}:{v}");
        acc
    });
    let signed_headers = hs.iter().map(|(k, _)| *k).collect::<Vec<_>>().join(";");
    let creq = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        req.method,
        req.canonical_uri,
        canonical_query(req.query),
        canonical_headers,
        signed_headers,
        req.payload_hash
    );
    let sc = scope(req.time, req.region);
    let sts = format!(
        "AWS4-HMAC-SHA256\n{}\n{sc}\n{}",
        req.time.to_basic(),
        sha256_hex(creq.as_bytes())
    );
    let basic = req.time.to_basic();
    let mut k = hmac_sha256(
        format!("AWS4{}", creds.secret_key).as_bytes(),
        &basic.as_bytes()[..8],
    );
    for parte in [req.region, "s3", "aws4_request"] {
        k = hmac_sha256(&k, parte.as_bytes());
    }
    (signed_headers, hex(&hmac_sha256(&k, sts.as_bytes())))
}

#[cfg(test)]
mod tests {
    use super::{Credentials, ToSign, UNSIGNED_PAYLOAD, sign};
    use crate::platform::domain::object_store::UtcTime;

    fn exemplo() -> Credentials {
        // Credencial de exemplo publicada na documentação da AWS (não é segredo).
        Credentials {
            access_key: "AKIAIOSFODNN7EXAMPLE".into(),
            secret_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
        }
    }

    fn quando() -> UtcTime {
        UtcTime::parse_rfc3339("2013-05-24T00:00:00Z").unwrap()
    }

    /// Vetor "GET Object" da documentação do `SigV4` para S3 (V-77).
    #[test]
    fn sigv4_vetor_da_aws_get_object() {
        let vazio = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let headers = [
            (
                "host".to_owned(),
                "examplebucket.s3.amazonaws.com".to_owned(),
            ),
            ("range".to_owned(), "bytes=0-9".to_owned()),
            ("x-amz-content-sha256".to_owned(), vazio.to_owned()),
            ("x-amz-date".to_owned(), "20130524T000000Z".to_owned()),
        ];
        let (sh, sig) = sign(
            &ToSign {
                method: "GET",
                canonical_uri: "/test.txt",
                query: &[],
                headers: &headers,
                payload_hash: vazio,
                time: quando(),
                region: "us-east-1",
            },
            &exemplo(),
        );
        assert_eq!(sh, "host;range;x-amz-content-sha256;x-amz-date");
        assert_eq!(
            sig,
            "f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    /// Vetor de URL pré-assinada da documentação do `SigV4` para S3 (V-77).
    #[test]
    fn sigv4_vetor_da_aws_url_pre_assinada() {
        let q: Vec<(String, String)> = [
            ("X-Amz-Algorithm", "AWS4-HMAC-SHA256"),
            (
                "X-Amz-Credential",
                "AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request",
            ),
            ("X-Amz-Date", "20130524T000000Z"),
            ("X-Amz-Expires", "86400"),
            ("X-Amz-SignedHeaders", "host"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
        let headers = [(
            "host".to_owned(),
            "examplebucket.s3.amazonaws.com".to_owned(),
        )];
        let (_, sig) = sign(
            &ToSign {
                method: "GET",
                canonical_uri: "/test.txt",
                query: &q,
                headers: &headers,
                payload_hash: UNSIGNED_PAYLOAD,
                time: quando(),
                region: "us-east-1",
            },
            &exemplo(),
        );
        assert_eq!(
            sig,
            "aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
        );
    }

    #[test]
    fn segredo_nao_aparece_no_debug() {
        assert!(!format!("{:?}", exemplo()).contains("EXAMPLEKEY"));
    }
}
