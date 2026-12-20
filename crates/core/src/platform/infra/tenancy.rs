//! Transação com contexto de órgão (seção 11, item 3; ADR 0002; RNF-01).
//!
//! Toda transação da aplicação começa por [`begin`], que fixa `app.tenant_id` e
//! `app.person_id` com `set_config(..., true)` (local à transação, seguro com *pooler*
//! em modo transação) e parâmetros ligados, nunca texto interpolado. Sem o contexto, as
//! políticas de linha fazem `current_setting` falhar e a consulta é abortada (falha
//! fechada). A conexão só é alcançável por [`TenantTx`].

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use crate::platform::domain::request_context::RequestContext;

/// Opções de *pool* da aplicação. Uma conexão que chegue ao *pool*, ou saia dele, com
/// `app.tenant_id` ou `app.person_id` definidos fora de uma transação (por exemplo, um
/// `set_config(..., false)` indevido) é descartada: o contexto de um órgão nunca passa
/// para a requisição seguinte, e a falha fechada continua valendo.
#[must_use]
pub fn pool_options() -> PgPoolOptions {
    PgPoolOptions::new()
        .before_acquire(|conn, _| Box::pin(async move { sem_contexto_de_sessao(conn).await }))
        .after_release(|conn, _| Box::pin(async move { sem_contexto_de_sessao(conn).await }))
}

async fn sem_contexto_de_sessao(conn: &mut PgConnection) -> Result<bool, sqlx::Error> {
    let (tenant, pessoa): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT current_setting('app.tenant_id', true), current_setting('app.person_id', true)",
    )
    .fetch_one(conn)
    .await?;
    Ok(tenant.unwrap_or_default().is_empty() && pessoa.unwrap_or_default().is_empty())
}

/// Transação aberta com o contexto do órgão já fixado.
pub struct TenantTx {
    tx: Transaction<'static, Postgres>,
    ctx: RequestContext,
}

impl TenantTx {
    /// Contexto da transação.
    #[must_use]
    pub fn context(&self) -> &RequestContext {
        &self.ctx
    }

    /// Conexão para os repositórios do contexto.
    pub fn conn(&mut self) -> &mut PgConnection {
        &mut self.tx
    }

    /// Confirma a transação.
    ///
    /// # Errors
    ///
    /// Erro do banco ao confirmar.
    pub async fn commit(self) -> Result<(), TenancyError> {
        self.tx.commit().await.map_err(TenancyError::Database)
    }

    /// Desfaz a transação.
    ///
    /// # Errors
    ///
    /// Erro do banco ao desfazer.
    pub async fn rollback(self) -> Result<(), TenancyError> {
        self.tx.rollback().await.map_err(TenancyError::Database)
    }
}

/// Abre uma transação e fixa o contexto do órgão e da pessoa.
///
/// # Errors
///
/// [`TenancyError::Database`] se o banco recusar; [`TenancyError::ContextMismatch`] se,
/// depois de fixado, o contexto lido no banco divergir do pedido.
pub async fn begin(pool: &PgPool, ctx: &RequestContext) -> Result<TenantTx, TenancyError> {
    let mut tx = pool.begin().await.map_err(TenancyError::Database)?;
    let tenant = ctx.tenant_id().to_string();
    let person = ctx.person_id().to_string();
    let (lido,): (String,) = sqlx::query_as(
        "SELECT set_config('app.tenant_id', $1, true) || '|' || set_config('app.person_id', $2, true)",
    )
    .bind(&tenant)
    .bind(&person)
    .fetch_one(&mut *tx)
    .await
    .map_err(TenancyError::Database)?;
    if lido != format!("{tenant}|{person}") {
        return Err(TenancyError::ContextMismatch);
    }
    Ok(TenantTx {
        tx,
        ctx: ctx.clone(),
    })
}

/// Erro ao abrir a transação com contexto.
#[derive(Debug, thiserror::Error)]
pub enum TenancyError {
    /// Erro do banco.
    #[error("erro do banco: {0}")]
    Database(#[source] sqlx::Error),
    /// O contexto lido no banco diverge do pedido.
    #[error("contexto do órgão divergente depois de fixado")]
    ContextMismatch,
}
