//! Borda HTTP do `core` (seção 11; ADRs 0001, 0040, 0043 e 0044; F06b).
//!
//! - **mTLS obrigatório** pelo `crypto::tls::Acceptor`: TLS 1.3, só `X25519MLKEM768`, e
//!   o cliente precisa de identidade SPIFFE da lista da porta (na porta de borda, só o
//!   `envoy`; `mcp` e `compat` terão portas próprias).
//! - **Identidade só do JWT**, validado pelo JWKS em cache. Nenhum cabeçalho (inclusive
//!   `x-tenant-id`, `x-forwarded-*` e os que o Envoy acrescenta) entra no contexto.
//! - **Denylist** com cache e consulta ao PostgreSQL; banco indisponível recusa.
//! - Toda negativa vai ao [`AccessDenialSink`] (o `access_log` chega na F09, ADR 0043),
//!   e a resposta ao cliente é só `401` (ou `503`), sem o motivo.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use jequitiba_crypto::jwt::Validation;
use jequitiba_crypto::spiffe::SpiffeId;
use jequitiba_crypto::tls::Acceptor;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

use crate::platform::app::identity::context_from_claims;
use crate::platform::domain::request_context::{ActingVia, RequestContext};
use crate::platform::infra::denylist::{Denylist, SessionStatus};
use crate::platform::infra::jwks::JwksCache;

/// Motivo de uma negativa de autenticação (para o `access_log`; nunca vai ao cliente).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DenialReason {
    /// *Handshake* recusado: sem certificado, identidade fora da lista ou sem o grupo
    /// híbrido.
    Mtls,
    /// Sem `Authorization: Bearer`.
    MissingToken,
    /// Token recusado pela validação (assinatura, emissor, audiência, validade, tipo).
    InvalidToken,
    /// Token válido sem órgão, pessoa ou sessão válidos.
    Identity,
    /// Sessão revogada.
    Revoked,
    /// Denylist indisponível (banco fora): recusa por precaução.
    DenylistUnavailable,
}

/// Negativa de autenticação na borda.
#[derive(Debug, Clone)]
pub struct AccessDenial {
    /// Motivo.
    pub reason: DenialReason,
    /// Detalhe para o registro (curto e escapado; sem token).
    pub detail: String,
    /// Identidade SPIFFE de quem conectou, se o *handshake* chegou até ela.
    pub peer: Option<String>,
    /// Caminho pedido (sem a query).
    pub path: Option<String>,
    /// Órgão, quando o token chegou a ser validado.
    pub tenant: Option<String>,
}

/// Destino das negativas de autenticação (ADR 0043). Na F09, o `access_log`.
pub trait AccessDenialSink: Send + Sync {
    /// Registra uma negativa.
    fn record(&self, denial: AccessDenial);
}

/// Estado da borda.
pub struct EdgeState {
    /// JWKS em cache.
    pub jwks: JwksCache,
    /// Regras do token (emissor, audiência, tipo).
    pub validation: Validation,
    /// Denylist de sessões.
    pub denylist: Denylist,
    /// Destino das negativas.
    pub sink: Arc<dyn AccessDenialSink>,
    /// Canal desta porta (a porta de borda web é `ui`).
    pub acting_via: ActingVia,
}

/// Identidade SPIFFE de quem conectou (extensão da requisição).
#[derive(Debug, Clone)]
struct Peer(SpiffeId);

fn texto_curto(s: &str) -> String {
    let curto: String = s.chars().take(160).collect();
    format!("{curto:?}")
}

fn agora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn negar(
    st: &EdgeState,
    req: &Request,
    reason: DenialReason,
    detail: &str,
    tenant: Option<String>,
) -> Response {
    st.sink.record(AccessDenial {
        reason,
        detail: texto_curto(detail),
        peer: req.extensions().get::<Peer>().map(|p| p.0.to_string()),
        path: Some(texto_curto(req.uri().path())),
        tenant,
    });
    let status = if reason == DenialReason::DenylistUnavailable {
        StatusCode::SERVICE_UNAVAILABLE
    } else {
        StatusCode::UNAUTHORIZED
    };
    (status, [(header::WWW_AUTHENTICATE, "Bearer")]).into_response()
}

async fn autenticar(State(st): State<Arc<EdgeState>>, mut req: Request, next: Next) -> Response {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::to_owned);
    let Some(token) = token else {
        return negar(&st, &req, DenialReason::MissingToken, "sem Bearer", None);
    };
    let claims = match st.jwks.verify(&token, &st.validation, agora()).await {
        Ok(c) => c,
        Err(e) => return negar(&st, &req, DenialReason::InvalidToken, &e.to_string(), None),
    };
    let ctx = match context_from_claims(&claims, st.acting_via) {
        Ok(c) => c,
        Err(e) => return negar(&st, &req, DenialReason::Identity, &e.to_string(), None),
    };
    let tenant = Some(ctx.tenant_id().to_string());
    match st.denylist.status(&ctx).await {
        Ok((SessionStatus::Active, _)) => {}
        Ok((SessionStatus::Revoked, _)) => {
            return negar(&st, &req, DenialReason::Revoked, "sessão revogada", tenant);
        }
        Err(e) => {
            return negar(
                &st,
                &req,
                DenialReason::DenylistUnavailable,
                &e.to_string(),
                tenant,
            );
        }
    }
    req.extensions_mut().insert(Arc::new(ctx));
    next.run(req).await
}

/// `GET /v1/eu`: o contexto da requisição, como o `core` o vê (diagnóstico do M0).
async fn eu(req: Request) -> Response {
    let Some(ctx) = req.extensions().get::<Arc<RequestContext>>() else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let corpo = serde_json::json!({
        "tenant_id": ctx.tenant_id().to_string(),
        "person_id": ctx.person_id().to_string(),
        "acting_via": format!("{:?}", ctx.acting_via()),
    })
    .to_string();
    (
        [(header::CONTENT_TYPE, "application/json")],
        Body::from(corpo),
    )
        .into_response()
}

/// Rotas da borda, todas atrás da autenticação.
pub fn router(state: Arc<EdgeState>) -> Router {
    Router::new()
        .route("/v1/eu", get(eu))
        .layer(from_fn_with_state(state.clone(), autenticar))
        .with_state(state)
}

/// Limites de conexão da borda (negação de serviço antes e depois do mTLS).
#[derive(Debug, Clone, Copy)]
pub struct EdgeLimits {
    /// Tempo máximo do *handshake* TLS (antes de qualquer certificado ser conferido).
    pub handshake_timeout: Duration,
    /// Tempo máximo para chegarem os cabeçalhos de cada requisição, inclusive a espera
    /// entre requisições na mesma conexão.
    pub header_timeout: Duration,
    /// Conexões simultâneas; além disso, a conexão nova espera.
    pub max_connections: usize,
}

impl Default for EdgeLimits {
    fn default() -> Self {
        Self {
            handshake_timeout: Duration::from_secs(10),
            header_timeout: Duration::from_secs(10),
            max_connections: 1024,
        }
    }
}

fn negativa_mtls(sink: &Arc<dyn AccessDenialSink>, detalhe: &str) {
    sink.record(AccessDenial {
        reason: DenialReason::Mtls,
        detail: texto_curto(detalhe),
        peer: None,
        path: None,
        tenant: None,
    });
}

/// Serve `app` em `listener` com mTLS. Cada conexão roda numa tarefa, com *handshake*
/// limitado no tempo e número de conexões limitado; *handshake* recusado ou lento vira
/// negativa `Mtls` no `sink`. Erros do `accept` (por exemplo, falta de descritores) não
/// derrubam a borda: espera um pouco e continua.
pub async fn serve(
    listener: TcpListener,
    acceptor: Acceptor,
    app: Router,
    sink: Arc<dyn AccessDenialSink>,
    limits: EdgeLimits,
) {
    let vagas = Arc::new(Semaphore::new(limits.max_connections));
    loop {
        let Ok(vaga) = vagas.clone().acquire_owned().await else {
            return;
        };
        let Ok((tcp, _)) = listener.accept().await else {
            drop(vaga);
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let acceptor = acceptor.clone();
        let app = app.clone();
        let sink = sink.clone();
        tokio::spawn(async move {
            let _vaga = vaga;
            let (stream, peer) =
                match tokio::time::timeout(limits.handshake_timeout, acceptor.accept(tcp)).await {
                    Ok(Ok(x)) => x,
                    Ok(Err(e)) => return negativa_mtls(&sink, &e.to_string()),
                    Err(_) => return negativa_mtls(&sink, "handshake: tempo esgotado"),
                };
            let app = app.layer(axum::Extension(Peer(peer)));
            let svc = TowerToHyperService::new(app);
            let _ = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(limits.header_timeout)
                .serve_connection(TokioIo::new(stream), svc)
                .await;
        });
    }
}
