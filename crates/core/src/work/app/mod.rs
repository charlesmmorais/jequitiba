//! Camada `app` do contexto `work`. Casos de uso: recebem `RequestContext`, chamam `authz::check` e gravam `AuditEvent` na mesma transação (seção 15).
