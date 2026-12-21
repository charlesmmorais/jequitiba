//! Identidade a partir do JWT validado (seção 11, itens 1 e 2; ADR 0001; F06b).
//!
//! As *claims* chegam já verificadas por `jequitiba_crypto::jwt::verify`: o tipo
//! [`VerifiedClaims`] só sai de lá. Daqui sai o
//! [`RequestContext`] imutável. O órgão vem **só** da claim `tenant_id` (S-1), nunca de
//! cabeçalho. Sem órgão, pessoa ou sessão válidos, a requisição é recusada com `401`. O
//! canal (`acting_via`) é decidido pela porta de entrada (web, API, MCP), nunca pelo
//! token.
//!
//! Suposição S-6 (`docs/perguntas.md`): até a tabela de pessoas do M1, `person_id` é o
//! `sub` do Keycloak (UUID do usuário no realm).

use jequitiba_crypto::jwt::VerifiedClaims;

use crate::platform::domain::request_context::{
    ActingVia, ContextError, PersonId, RequestContext, TenantId,
};

/// Monta o contexto a partir das *claims* validadas e do canal da porta de entrada.
///
/// # Errors
///
/// [`IdentityError::Unauthorized`] se faltar `tenant_id`, `sub` ou `sid`, ou se algum
/// deles for inválido; a borda responde `401` sem detalhar o motivo.
pub fn context_from_claims(
    claims: &VerifiedClaims,
    acting_via: ActingVia,
) -> Result<RequestContext, IdentityError> {
    let texto = |c: &'static str| claims.str(c).ok_or(IdentityError::Unauthorized(c));
    let tenant: TenantId = texto("tenant_id")?
        .parse()
        .map_err(|_: ContextError| IdentityError::Unauthorized("tenant_id"))?;
    let pessoa: PersonId = texto("sub")?
        .parse()
        .map_err(|_: ContextError| IdentityError::Unauthorized("sub"))?;
    let sessao = texto("sid")?;
    RequestContext::new(tenant, pessoa, acting_via, sessao, None)
        .map_err(|_| IdentityError::Unauthorized("sid"))
}

/// Recusa de identidade. O campo diz qual *claim* falhou (para o `access_log`, ADR
/// 0043); a resposta ao cliente é só `401`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum IdentityError {
    /// Claim ausente ou inválida.
    #[error("não autenticado: claim {0}")]
    Unauthorized(&'static str),
}

#[cfg(test)]
mod tests {
    use jequitiba_crypto::jwt::VerifiedClaims;
    use serde_json::{Value, json};

    use super::{IdentityError, context_from_claims};
    use crate::platform::domain::request_context::ActingVia;

    fn claims(v: &Value) -> VerifiedClaims {
        VerifiedClaims::for_tests(v.as_object().expect("objeto").clone())
    }

    fn base() -> Value {
        json!({
            "tenant_id": "01940000-0000-7000-8000-00000000000a",
            "sub": "01940000-0000-7000-8000-0000000000a1",
            "sid": "sessao-1"
        })
    }

    #[test]
    fn adr_0001_contexto_vem_das_claims_e_o_canal_da_porta() {
        let ctx = context_from_claims(&claims(&base()), ActingVia::Ui).expect("contexto");
        assert_eq!(
            ctx.tenant_id().to_string(),
            "01940000-0000-7000-8000-00000000000a"
        );
        assert_eq!(ctx.session_id(), "sessao-1");
        assert_eq!(ctx.acting_via(), ActingVia::Ui);
        // Uma claim `acting_via` no token não muda o canal.
        let mut c = base();
        c["acting_via"] = json!("ui");
        let ctx = context_from_claims(&claims(&c), ActingVia::Mcp).expect("contexto");
        assert_eq!(ctx.acting_via(), ActingVia::Mcp);
    }

    #[test]
    fn adr_0001_sem_orgao_pessoa_ou_sessao_validos_e_401() {
        for (campo, valor) in [
            ("tenant_id", Value::Null),
            ("tenant_id", json!("")),
            ("tenant_id", json!("00000000-0000-0000-0000-000000000000")),
            ("tenant_id", json!("orgao-a")),
            ("tenant_id", json!(42)),
            ("sub", Value::Null),
            ("sub", json!("usuario")),
            ("sid", Value::Null),
            ("sid", json!("")),
        ] {
            let mut c = base();
            if valor.is_null() {
                c.as_object_mut().expect("obj").remove(campo);
            } else {
                c[campo] = valor;
            }
            let erro = context_from_claims(&claims(&c), ActingVia::Ui).expect_err(campo);
            assert_eq!(erro, IdentityError::Unauthorized(campo), "{campo}");
        }
    }
}
