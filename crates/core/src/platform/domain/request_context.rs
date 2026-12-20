//! Contexto de requisição imutável (seção 11, itens 2 e 3).
//!
//! Montado pelo `core` a partir do JWT validado (F06). Nenhuma função de repositório
//! aceita chamada sem ele, e toda transação começa fixando `app.tenant_id` e
//! `app.person_id` a partir dele.

use std::fmt;
use std::str::FromStr;

/// Identificador de 128 bits no formato textual canônico do UUID
/// (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, minúsculo ou maiúsculo na leitura,
/// minúsculo na escrita). Só a biblioteca padrão: a camada `domain` não depende de
/// crate externo (seção 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id128(u128);

impl Id128 {
    /// Cria a partir do valor numérico.
    #[must_use]
    pub const fn from_u128(v: u128) -> Self {
        Self(v)
    }

    /// Valor numérico.
    #[must_use]
    pub const fn as_u128(self) -> u128 {
        self.0
    }
}

impl fmt::Display for Id128 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let h = format!("{:032x}", self.0);
        write!(
            f,
            "{}-{}-{}-{}-{}",
            &h[0..8],
            &h[8..12],
            &h[12..16],
            &h[16..20],
            &h[20..32]
        )
    }
}

impl FromStr for Id128 {
    type Err = ContextError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();
        let hyphens_ok = bytes.len() == 36
            && [8, 13, 18, 23].iter().all(|&i| bytes[i] == b'-')
            && bytes
                .iter()
                .enumerate()
                .all(|(i, b)| [8, 13, 18, 23].contains(&i) || b.is_ascii_hexdigit());
        if !hyphens_ok {
            return Err(ContextError::InvalidId(s.to_owned()));
        }
        let hex: String = s.chars().filter(|c| *c != '-').collect();
        u128::from_str_radix(&hex, 16)
            .map(Self)
            .map_err(|_| ContextError::InvalidId(s.to_owned()))
    }
}

/// Órgão (inquilino). O nulo (`00000000-…`) não é aceito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TenantId(Id128);

/// Pessoa que age. O nulo não é aceito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PersonId(Id128);

macro_rules! id_newtype {
    ($t:ident) => {
        impl $t {
            /// Cria o identificador; recusa o UUID nulo.
            ///
            /// # Errors
            ///
            /// [`ContextError::NilId`] se o valor for zero.
            pub const fn new(id: Id128) -> Result<Self, ContextError> {
                if id.as_u128() == 0 {
                    Err(ContextError::NilId)
                } else {
                    Ok(Self(id))
                }
            }

            /// Identificador subjacente.
            #[must_use]
            pub const fn id(self) -> Id128 {
                self.0
            }
        }

        impl FromStr for $t {
            type Err = ContextError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::new(s.parse()?)
            }
        }

        impl fmt::Display for $t {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}
id_newtype!(TenantId);
id_newtype!(PersonId);

/// Canal pelo qual a pessoa age (seção 11, item 2). Os canais automatizados nunca
/// praticam ato A3 (regra inviolável; ADR 0006).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActingVia {
    /// Interface web.
    Ui,
    /// Aplicativo móvel.
    Mobile,
    /// API direta de integração.
    Api,
    /// Servidor MCP.
    Mcp,
    /// Contexto de IA agindo em nome da pessoa.
    Ai,
    /// Extensão de terceiro.
    Extension,
}

impl ActingVia {
    /// Canais que nunca podem praticar ato A3 (`ai`, `mcp` e `extension`).
    #[must_use]
    pub const fn is_a3_blocked(self) -> bool {
        matches!(self, Self::Ai | Self::Mcp | Self::Extension)
    }

    /// Valor gravado na auditoria e nas políticas Cedar.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ui => "ui",
            Self::Mobile => "mobile",
            Self::Api => "api",
            Self::Mcp => "mcp",
            Self::Ai => "ai",
            Self::Extension => "extension",
        }
    }
}

impl FromStr for ActingVia {
    type Err = ContextError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        [
            Self::Ui,
            Self::Mobile,
            Self::Api,
            Self::Mcp,
            Self::Ai,
            Self::Extension,
        ]
        .into_iter()
        .find(|v| v.as_str() == s)
        .ok_or_else(|| ContextError::InvalidActingVia(s.to_owned()))
    }
}

/// Contexto imutável de uma requisição: só se lê depois de criado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestContext {
    tenant_id: TenantId,
    person_id: PersonId,
    acting_via: ActingVia,
    session_id: String,
    origin: Option<String>,
}

impl RequestContext {
    /// Monta o contexto. `session_id` não pode ser vazio nem passar de 200 caracteres.
    ///
    /// # Errors
    ///
    /// [`ContextError::InvalidSession`] se o identificador de sessão for inválido.
    pub fn new(
        tenant_id: TenantId,
        person_id: PersonId,
        acting_via: ActingVia,
        session_id: impl Into<String>,
        origin: Option<String>,
    ) -> Result<Self, ContextError> {
        let session_id = session_id.into();
        if session_id.is_empty() || session_id.chars().count() > 200 {
            return Err(ContextError::InvalidSession);
        }
        Ok(Self {
            tenant_id,
            person_id,
            acting_via,
            session_id,
            origin,
        })
    }

    /// Órgão.
    #[must_use]
    pub const fn tenant_id(&self) -> TenantId {
        self.tenant_id
    }

    /// Pessoa.
    #[must_use]
    pub const fn person_id(&self) -> PersonId {
        self.person_id
    }

    /// Canal.
    #[must_use]
    pub const fn acting_via(&self) -> ActingVia {
        self.acting_via
    }

    /// Sessão.
    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Origem opcional (por exemplo, a proposta A2 ou o cliente MCP).
    #[must_use]
    pub fn origin(&self) -> Option<&str> {
        self.origin.as_deref()
    }
}

/// Erro ao montar o contexto.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ContextError {
    /// Texto que não é UUID canônico.
    #[error("identificador inválido: {0:?}")]
    InvalidId(String),
    /// UUID nulo.
    #[error("identificador nulo não é aceito")]
    NilId,
    /// Canal desconhecido.
    #[error("canal (acting_via) desconhecido: {0:?}")]
    InvalidActingVia(String),
    /// Sessão vazia ou longa demais.
    #[error("identificador de sessão inválido")]
    InvalidSession,
}

#[cfg(test)]
mod tests {
    use super::{ActingVia, ContextError, Id128, PersonId, RequestContext, TenantId};

    const A: &str = "01940000-0000-7000-8000-00000000000a";

    #[test]
    fn rnf_01_id_ida_e_volta_no_formato_canonico() {
        let id: Id128 = A.parse().expect("uuid válido");
        assert_eq!(id.to_string(), A);
        let upper: Id128 = A.to_uppercase().parse().expect("maiúsculo aceito");
        assert_eq!(upper, id);
    }

    #[test]
    fn rnf_01_id_invalido_ou_nulo_e_recusado() {
        for s in [
            "",
            "0194",
            "01940000000070008000000000000000000a",
            "01940000-0000-7000-8000-00000000000g",
            "01940000-0000-7000-8000-00000000000a ",
            "+1940000-0000-7000-8000-00000000000a",
        ] {
            assert!(
                matches!(s.parse::<Id128>(), Err(ContextError::InvalidId(_))),
                "{s:?}"
            );
        }
        assert_eq!(
            "00000000-0000-0000-0000-000000000000".parse::<TenantId>(),
            Err(ContextError::NilId)
        );
    }

    #[test]
    fn a3_canais_automatizados_sao_bloqueados() {
        for v in ["ai", "mcp", "extension"] {
            assert!(
                v.parse::<ActingVia>().expect("canal").is_a3_blocked(),
                "{v}"
            );
        }
        for v in ["ui", "mobile", "api"] {
            assert!(
                !v.parse::<ActingVia>().expect("canal").is_a3_blocked(),
                "{v}"
            );
        }
        assert!(matches!(
            "robo".parse::<ActingVia>(),
            Err(ContextError::InvalidActingVia(_))
        ));
    }

    #[test]
    fn rnf_01_contexto_exige_sessao_valida() {
        let t: TenantId = A.parse().expect("tenant");
        let p: PersonId = A.parse().expect("pessoa");
        assert_eq!(
            RequestContext::new(t, p, ActingVia::Ui, "", None),
            Err(ContextError::InvalidSession)
        );
        let ctx =
            RequestContext::new(t, p, ActingVia::Api, "s-1", Some("teste".into())).expect("ok");
        assert_eq!(ctx.tenant_id(), t);
        assert_eq!(ctx.session_id(), "s-1");
        assert_eq!(ctx.origin(), Some("teste"));
    }
}
