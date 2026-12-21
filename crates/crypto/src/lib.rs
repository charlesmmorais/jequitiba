//! Porta única do Jequitibá para primitivas criptográficas (ADR 0044, decisão 1).
//!
//! Nenhum outro crate do workspace chama primitiva criptográfica nem depende de
//! biblioteca criptográfica: o teste de arquitetura (`crates/arch-tests`) falha o
//! build se isso acontecer.
//!
//! Todo dado assinado, cifrado ou com hash grava o identificador do algoritmo usado.
//! Os identificadores aceitos formam uma **lista fechada** ([`Algorithm`]): um
//! identificador fora dela é recusado ([`AlgorithmError::Unknown`]), e quem o recebe
//! trata o dado como inválido (por exemplo, a raiz de Merkle com `alg` desconhecido,
//! na F09).
//!
//! Primitivas pelo provedor aws-lc-rs (V-36): resumo e MAC ([`digest`]), TLS interno
//! com troca de chaves só híbrida e mTLS SPIFFE ([`tls`], [`spiffe`]; F06a).

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod digest;
pub mod jwt;
pub mod spiffe;
pub mod tls;

use std::fmt;

/// Finalidade de um algoritmo da lista fechada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Purpose {
    /// Resumo criptográfico (por exemplo, `hash_alg` da trilha de auditoria, ADR 0042).
    Hash,
    /// Cifra autenticada (envelope de DEK por documento, F10).
    Aead,
    /// Troca de chaves do TLS (ADR 0044, decisão 2).
    KeyExchange,
    /// Assinatura própria da plataforma (ADR 0044, decisão 3).
    Signature,
    /// Verificação de assinatura de token de identidade emitido pelo Keycloak (ADR 0001;
    /// ADR 0044, adendo 1). Só verificação: a plataforma não assina tokens.
    TokenSignature,
}

/// Algoritmos aceitos pelo Jequitibá. A lista é fechada: acrescentar um algoritmo
/// exige mudar este tipo, `security/crypto-allowlist.yaml` (F11) e o ADR que o decide.
///
/// Só entram algoritmos já decididos nos ADRs. O algoritmo clássico que acompanha o
/// ML-DSA-65 nas assinaturas híbridas (ADR 0044, decisão 3) ainda não foi escolhido e
/// entra no M1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Algorithm {
    /// SHA-256 (ADR 0042; P-24).
    Sha256,
    /// AES-256-GCM (envelope por documento; ADR 0014).
    Aes256Gcm,
    /// Troca de chaves híbrida X25519 + ML-KEM-768 (ADR 0044, decisão 2).
    X25519MlKem768,
    /// ML-DSA-65 (FIPS 204), parte pós-quântica da assinatura híbrida (ADR 0044, decisão 3).
    MlDsa65,
    /// RS256 (RSASSA-PKCS1-v1_5 com SHA-256), só para verificar JWT do Keycloak (ADR 0044, adendo 1).
    Rs256,
}

impl Algorithm {
    /// Todos os algoritmos da lista fechada.
    pub const ALL: [Self; 5] = [
        Self::Sha256,
        Self::Aes256Gcm,
        Self::X25519MlKem768,
        Self::MlDsa65,
        Self::Rs256,
    ];

    /// Identificador gravado junto do dado. A comparação é exata (sem normalizar
    /// maiúsculas, espaços ou variantes de grafia).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sha256 => "sha-256",
            Self::Aes256Gcm => "aes-256-gcm",
            Self::X25519MlKem768 => "X25519MLKEM768",
            Self::MlDsa65 => "ml-dsa-65",
            Self::Rs256 => "RS256",
        }
    }

    /// Finalidade do algoritmo.
    #[must_use]
    pub const fn purpose(self) -> Purpose {
        match self {
            Self::Sha256 => Purpose::Hash,
            Self::Aes256Gcm => Purpose::Aead,
            Self::X25519MlKem768 => Purpose::KeyExchange,
            Self::MlDsa65 => Purpose::Signature,
            Self::Rs256 => Purpose::TokenSignature,
        }
    }

    /// Lê um identificador gravado. Recusa qualquer identificador fora da lista fechada.
    ///
    /// # Errors
    ///
    /// [`AlgorithmError::Unknown`] se o identificador não estiver na lista.
    pub fn from_id(id: &str) -> Result<Self, AlgorithmError> {
        Self::ALL
            .into_iter()
            .find(|a| a.id() == id)
            .ok_or_else(|| AlgorithmError::Unknown(id.to_owned()))
    }

    /// Lê um identificador e exige a finalidade esperada (por exemplo, um `hash_alg`
    /// tem de ser de [`Purpose::Hash`]).
    ///
    /// # Errors
    ///
    /// [`AlgorithmError::Unknown`] se o identificador não estiver na lista;
    /// [`AlgorithmError::WrongPurpose`] se a finalidade for outra.
    pub fn from_id_for(id: &str, expected: Purpose) -> Result<Self, AlgorithmError> {
        let alg = Self::from_id(id)?;
        if alg.purpose() == expected {
            Ok(alg)
        } else {
            Err(AlgorithmError::WrongPurpose {
                id: id.to_owned(),
                expected,
                actual: alg.purpose(),
            })
        }
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// Erro ao ler um identificador de algoritmo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AlgorithmError {
    /// Identificador fora da lista fechada.
    #[error("algoritmo fora da lista fechada: {0:?}")]
    Unknown(String),
    /// Identificador da lista, mas com finalidade diferente da esperada.
    #[error("algoritmo {id:?} é de {actual:?}, esperado {expected:?}")]
    WrongPurpose {
        /// Identificador lido.
        id: String,
        /// Finalidade esperada.
        expected: Purpose,
        /// Finalidade do algoritmo lido.
        actual: Purpose,
    },
}

#[cfg(test)]
mod tests {
    use super::{Algorithm, AlgorithmError, Purpose};

    #[test]
    fn adr_0044_identificadores_sao_unicos_e_voltam_ao_mesmo_algoritmo() {
        for alg in Algorithm::ALL {
            assert_eq!(Algorithm::from_id(alg.id()), Ok(alg));
            assert_eq!(alg.to_string(), alg.id());
        }
        let mut ids: Vec<_> = Algorithm::ALL.iter().map(|a| a.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Algorithm::ALL.len());
    }

    #[test]
    fn adr_0044_identificador_fora_da_lista_e_recusado() {
        for id in [
            "", "md5", "sha-1", "sha-384", "SHA-256", "sha256", " sha-256", "rsa-1024", "x25519",
        ] {
            assert_eq!(
                Algorithm::from_id(id),
                Err(AlgorithmError::Unknown(id.to_owned())),
                "{id:?} deveria ser recusado"
            );
        }
    }

    #[test]
    fn adr_0042_hash_alg_exige_finalidade_de_hash() {
        assert_eq!(
            Algorithm::from_id_for("sha-256", Purpose::Hash),
            Ok(Algorithm::Sha256)
        );
        assert_eq!(
            Algorithm::from_id_for("ml-dsa-65", Purpose::Hash),
            Err(AlgorithmError::WrongPurpose {
                id: "ml-dsa-65".to_owned(),
                expected: Purpose::Hash,
                actual: Purpose::Signature,
            })
        );
    }
}
