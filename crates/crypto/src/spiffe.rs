//! Identidades SPIFFE no SAN URI de certificados X.509 (ADR 0040).
//!
//! O mesmo verificador vale para a CA de desenvolvimento do `compose` e para os SVIDs do
//! SPIRE no `kind`: o certificado precisa ter **exatamente um** SAN URI `spiffe://`, no
//! formato `spiffe://<domínio-de-confiança>/<caminho>`.

use std::fmt;

use x509_parser::extensions::GeneralName;
use x509_parser::prelude::{FromDer, X509Certificate};

/// Identidade SPIFFE válida.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpiffeId(String);

impl SpiffeId {
    /// Lê e valida uma identidade: esquema `spiffe`, domínio de confiança com letras
    /// minúsculas, dígitos, `.`, `-` e `_`, e caminho não vazio sem `.`/`..`, consulta
    /// nem fragmento.
    ///
    /// # Errors
    ///
    /// [`SpiffeError::Invalid`] se o texto não for uma identidade SPIFFE válida.
    pub fn parse(s: &str) -> Result<Self, SpiffeError> {
        // O texto recusado vai no erro (e pode chegar a log): no máximo 256 bytes.
        let invalido = || SpiffeError::Invalid(truncar(s, 256));
        // Limites da especificação SPIFFE: URI até 2048 bytes, domínio até 255.
        if s.len() > 2048 {
            return Err(invalido());
        }
        let resto = s.strip_prefix("spiffe://").ok_or_else(invalido)?;
        let (dominio, caminho) = resto.split_once('/').ok_or_else(invalido)?;
        let dominio_ok = !dominio.is_empty()
            && !dominio.bytes().all(|b| b == b'.')
            && dominio.len() <= 255
            && dominio
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-._".contains(&b));
        let caminho_ok = !caminho.is_empty()
            && caminho.split('/').all(|seg| {
                !seg.is_empty()
                    && seg != "."
                    && seg != ".."
                    && seg
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
            });
        if dominio_ok && caminho_ok {
            Ok(Self(s.to_owned()))
        } else {
            Err(invalido())
        }
    }

    /// Texto da identidade.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Lê a identidade SPIFFE de um certificado em DER.
    ///
    /// # Errors
    ///
    /// [`SpiffeError::Certificate`] se o DER não for um certificado;
    /// [`SpiffeError::Missing`] sem SAN URI; [`SpiffeError::Multiple`] com mais de um SAN
    /// URI (de qualquer esquema); [`SpiffeError::Invalid`] se o único URI não for
    /// `spiffe://` válido.
    pub fn from_certificate_der(der: &[u8]) -> Result<Self, SpiffeError> {
        let (_, cert) =
            X509Certificate::from_der(der).map_err(|e| SpiffeError::Certificate(e.to_string()))?;
        let san = cert
            .subject_alternative_name()
            .map_err(|e| SpiffeError::Certificate(e.to_string()))?;
        // X509-SVID: exatamente um SAN URI, de qualquer esquema. Um certificado com
        // `spiffe://…` e outro URI (ou dois `spiffe://`) é recusado, para que nenhuma
        // ferramenta o leia de outro jeito.
        let uris: Vec<&str> = san.map_or_else(Vec::new, |ext| {
            ext.value
                .general_names
                .iter()
                .filter_map(|n| match n {
                    GeneralName::URI(u) => Some(*u),
                    _ => None,
                })
                .collect()
        });
        match uris.as_slice() {
            [] => Err(SpiffeError::Missing),
            [u] => Self::parse(u),
            _ => Err(SpiffeError::Multiple),
        }
    }
}

/// Corta `s` em no máximo `max` bytes, sem partir caractere UTF-8.
fn truncar(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_owned();
    }
    let mut fim = max;
    while !s.is_char_boundary(fim) {
        fim -= 1;
    }
    format!("{}…", &s[..fim])
}

impl fmt::Display for SpiffeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Erro ao ler ou validar uma identidade SPIFFE.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SpiffeError {
    /// Texto que não é identidade SPIFFE válida.
    #[error("identidade SPIFFE inválida: {0:?}")]
    Invalid(String),
    /// Certificado sem SAN URI `spiffe://`.
    #[error("certificado sem SAN URI (identidade SPIFFE)")]
    Missing,
    /// Certificado com mais de uma identidade SPIFFE.
    #[error("certificado com mais de um SAN URI")]
    Multiple,
    /// DER que não é certificado X.509.
    #[error("certificado ilegível: {0}")]
    Certificate(String),
}

#[cfg(test)]
mod tests {
    use super::{SpiffeError, SpiffeId};

    #[test]
    fn adr_0040_identidade_valida_e_invalida() {
        for ok in [
            "spiffe://jequitiba.local/envoy",
            "spiffe://td/ns/prod/sa/core",
        ] {
            assert!(SpiffeId::parse(ok).is_ok(), "{ok}");
        }
        for ruim in [
            "",
            "https://jequitiba.local/envoy",
            "spiffe://jequitiba.local",
            "spiffe://jequitiba.local/",
            "spiffe://Jequitiba.local/envoy",
            "spiffe://jequitiba.local/../core",
            "spiffe://jequitiba.local/envoy?x=1",
            "spiffe://jequitiba.local/env oy",
            "spiffe:///envoy",
            "spiffe://./envoy",
            "spiffe://../envoy",
        ] {
            assert_eq!(
                SpiffeId::parse(ruim),
                Err(SpiffeError::Invalid(ruim.to_owned())),
                "{ruim:?}"
            );
        }
    }

    #[test]
    fn adr_0040_texto_recusado_e_truncado_no_erro() {
        let longo = format!("spiffe://td/{}", "a".repeat(3000));
        let Err(SpiffeError::Invalid(texto)) = SpiffeId::parse(&longo) else {
            panic!("deveria recusar URI acima de 2048 bytes");
        };
        assert!(texto.len() <= 256 + '…'.len_utf8(), "{}", texto.len());
    }

    #[test]
    fn adr_0040_truncamento_nao_corta_caractere_multibyte() {
        // "€" ocupa 3 bytes e cruza o byte 256: o corte recua para a fronteira.
        let longo = format!("spiffe://td/{}{}", "a".repeat(243), "€".repeat(1000));
        let Err(SpiffeError::Invalid(texto)) = SpiffeId::parse(&longo) else {
            panic!("deveria recusar URI acima de 2048 bytes");
        };
        assert!(texto.ends_with('…'), "{texto}");
        assert!(texto.len() <= 256 + '…'.len_utf8(), "{}", texto.len());
        assert!(!texto.contains('€'), "o € parcial não entra: {texto}");
    }
}
