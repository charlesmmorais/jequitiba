//! Camada `app` do contexto `platform`. Casos de uso: recebem `RequestContext`, chamam `authz::check` e gravam `AuditEvent` na mesma transação (seção 15).

pub mod authz;
pub mod identity;
