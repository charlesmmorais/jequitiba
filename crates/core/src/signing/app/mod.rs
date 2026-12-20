//! Camada `app` do contexto `signing`. Casos de uso: recebem `RequestContext`, chamam `authz::check` e gravam `AuditEvent` na mesma transação (seção 15).
