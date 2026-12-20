//! Camada `app` do contexto `records`. Casos de uso: recebem `RequestContext`, chamam `authz::check` e gravam `AuditEvent` na mesma transação (seção 15).
