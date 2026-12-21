//! Denylist de sessões (seção 11; F06b). Fonte de verdade: `jequitiba.revoked_sessions`
//! no PostgreSQL, com RLS. O Valkey é só cache, com resposta positiva e negativa:
//!
//! - cache com `1`: revogada; com `0`: não revogada (validade curta, [`NEGATIVE_TTL`]);
//! - cache sem resposta, com erro ou indisponível: consulta o PostgreSQL e regrava o
//!   cache;
//! - PostgreSQL com erro: **recusa** (nunca aceita por falta de cache).
//!
//! A revogação (gravar no banco e depois `1` no cache) chega com o `AuditEvent` na mesma
//! transação (F09). Se o cache falhar nessa hora, uma sessão com `0` em cache continua
//! aceita por até [`NEGATIVE_TTL`] (P-52).

use std::time::Duration;

use sqlx::PgPool;

use super::tenancy::{TenancyError, begin};
use super::valkey::ValkeyClient;
use crate::platform::domain::request_context::RequestContext;

/// Validade da resposta "não revogada" no cache.
pub const NEGATIVE_TTL: Duration = Duration::from_secs(30);

/// Resultado da consulta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    /// Sessão válida.
    Active,
    /// Sessão revogada.
    Revoked,
}

/// De onde veio a resposta (para métrica e teste).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Cache.
    Cache,
    /// PostgreSQL.
    Database,
}

/// Erro da denylist: a borda recusa a requisição.
#[derive(Debug, thiserror::Error)]
pub enum DenylistError {
    /// Banco indisponível ou contexto recusado.
    #[error("denylist indisponível: {0}")]
    Unavailable(#[from] TenancyError),
    /// Erro de consulta.
    #[error("denylist: {0}")]
    Database(#[from] sqlx::Error),
}

/// Denylist com cache opcional (sem Valkey, vai sempre ao banco).
#[derive(Clone)]
pub struct Denylist {
    pool: PgPool,
    cache: Option<ValkeyClient>,
}

fn chave(ctx: &RequestContext) -> String {
    format!("jq:sessao:{}:{}", ctx.tenant_id(), ctx.session_id())
}

impl Denylist {
    /// Cria a denylist.
    #[must_use]
    pub fn new(pool: PgPool, cache: Option<ValkeyClient>) -> Self {
        Self { pool, cache }
    }

    /// Estado da sessão do contexto.
    ///
    /// # Errors
    ///
    /// [`DenylistError`] se o banco falhar; quem chama recusa a requisição.
    pub async fn status(
        &self,
        ctx: &RequestContext,
    ) -> Result<(SessionStatus, Source), DenylistError> {
        if let Some(cache) = &self.cache {
            match cache.get(&chave(ctx)).await {
                Ok(Some(v)) if v == b"1" => return Ok((SessionStatus::Revoked, Source::Cache)),
                Ok(Some(v)) if v == b"0" => return Ok((SessionStatus::Active, Source::Cache)),
                // Ausente, valor inesperado ou erro: vai à fonte de verdade.
                _ => {}
            }
        }
        let mut tx = begin(&self.pool, ctx).await?;
        let (revogada,): (bool,) = sqlx::query_as(
            "SELECT EXISTS (SELECT 1 FROM jequitiba.revoked_sessions \
             WHERE session_id = $1 AND expires_at > now())",
        )
        .bind(ctx.session_id())
        .fetch_one(tx.conn())
        .await?;
        tx.rollback().await?;
        let status = if revogada {
            SessionStatus::Revoked
        } else {
            SessionStatus::Active
        };
        if let Some(cache) = &self.cache {
            let (valor, ttl): (&[u8], u64) = if revogada {
                // A revogação vale até o token vencer; uma hora cobre o maior token do
                // realm e é regravada se a consulta voltar ao banco.
                (b"1", 3600)
            } else {
                (b"0", NEGATIVE_TTL.as_secs())
            };
            // Falha ao regravar o cache não muda a resposta. O `0` só entra com `NX`:
            // uma revogação gravada no meio desta consulta (`1`) não é sobrescrita.
            let _ = if revogada {
                cache.set_ex(&chave(ctx), valor, ttl).await
            } else {
                cache.set_nx_ex(&chave(ctx), valor, ttl).await.map(|_| ())
            };
        }
        Ok((status, Source::Database))
    }
}
