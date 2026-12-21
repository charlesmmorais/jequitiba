//! Camada `port` do contexto `platform`. Interfaces públicas do contexto: o único caminho pelo qual os outros contextos o chamam (seção 15).
//!
//! `rustdoc` obrigatório em todo item público (ADR 0022).

#![deny(missing_docs)]

/// Autorização Cedar in-process (ADR 0006; seção 11).
pub use crate::platform::app::authz::{
    Authorizer, AuthzError, Decision, Denial, DenialSink, Resource, ResourceKind,
};
/// Identidade a partir do JWT validado (seção 11; ADR 0001).
pub use crate::platform::app::identity::{IdentityError, context_from_claims};
/// Contexto de requisição e seus identificadores (seção 11, item 2).
pub use crate::platform::domain::request_context::{
    ActingVia, ContextError, Id128, PersonId, RequestContext, TenantId,
};
/// Transação com contexto de órgão (seção 11, item 3).
pub use crate::platform::infra::tenancy::{TenancyError, TenantTx, begin, pool_options};
