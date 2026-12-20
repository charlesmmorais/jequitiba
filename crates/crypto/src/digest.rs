//! Resumo e MAC pela lista fechada (ADR 0044): SHA-256 e HMAC-SHA-256, pelo aws-lc-rs.

use aws_lc_rs::{digest, hmac};

use crate::Algorithm;

/// Resumo com o algoritmo identificado, para gravar junto do dado (ADR 0042).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    /// Algoritmo (sempre de finalidade [`crate::Purpose::Hash`]).
    pub alg: Algorithm,
    /// Valor.
    pub value: Vec<u8>,
}

/// SHA-256 de `dados`.
#[must_use]
pub fn sha256(dados: &[u8]) -> Digest {
    Digest {
        alg: Algorithm::Sha256,
        value: digest::digest(&digest::SHA256, dados).as_ref().to_vec(),
    }
}

/// HMAC-SHA-256 de `dados` com `chave` (assinatura de pedidos S3 `SigV4`, F08). O valor
/// não identifica o algoritmo: não o grave como dado; para gravar, use [`sha256`] ou um
/// tipo com `alg` (ADR 0044).
#[must_use]
pub fn hmac_sha256(chave: &[u8], dados: &[u8]) -> [u8; 32] {
    let k = hmac::Key::new(hmac::HMAC_SHA256, chave);
    let tag = hmac::sign(&k, dados);
    let mut saida = [0u8; 32];
    saida.copy_from_slice(tag.as_ref());
    saida
}

#[cfg(test)]
mod tests {
    use super::{hmac_sha256, sha256};
    use crate::Algorithm;

    fn hex(b: &[u8]) -> String {
        use std::fmt::Write as _;
        b.iter().fold(String::new(), |mut s, x| {
            let _ = write!(s, "{x:02x}");
            s
        })
    }

    #[test]
    fn adr_0042_sha256_vetor_conhecido_e_algoritmo_identificado() {
        let d = sha256(b"abc");
        assert_eq!(d.alg, Algorithm::Sha256);
        assert_eq!(
            hex(&d.value),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hmac_sha256_vetor_rfc_4231_caso_2() {
        let t = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
        assert_eq!(
            hex(&t),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }
}
