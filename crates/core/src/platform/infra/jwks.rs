//! JWKS do Keycloak em cache (seção 11, item 1; F06b). O `core` valida todo token pelo
//! JWKS, nunca por cabeçalho do Envoy.
//!
//! - Busca na primeira validação e quando o cache passa de `ttl`.
//! - `kid` desconhecido força nova busca (rotação de chave), no máximo uma a cada
//!   `min_refresh`, para que tokens com `kid` inventado não virem ataque ao Keycloak.
//! - Se a busca falhar, usa o conjunto anterior por até `max_stale`; depois disso, sem
//!   JWKS, todo token é recusado (falha fechada).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use jequitiba_crypto::jwt::{Jwks, JwtError, Validation, VerifiedClaims, verify};
use tokio::sync::Mutex;

/// Resultado de uma busca do JWKS: o JSON ou o motivo da falha.
pub type FetchResult = Result<String, String>;

/// De onde vem o JWKS (HTTPS ao Keycloak em produção; fixo nos testes).
pub trait JwksSource: Send + Sync {
    /// Busca o JSON do JWKS.
    fn fetch(&self) -> Pin<Box<dyn Future<Output = FetchResult> + Send + '_>>;
}

/// Prazos do cache.
#[derive(Debug, Clone, Copy)]
pub struct JwksTiming {
    /// Validade do conjunto em cache.
    pub ttl: Duration,
    /// Intervalo mínimo entre buscas forçadas por `kid` desconhecido.
    pub min_refresh: Duration,
    /// Por quanto tempo o conjunto antigo vale se a busca falhar.
    pub max_stale: Duration,
}

impl Default for JwksTiming {
    fn default() -> Self {
        Self {
            ttl: Duration::from_secs(300),
            min_refresh: Duration::from_secs(10),
            max_stale: Duration::from_secs(3600),
        }
    }
}

struct Estado {
    jwks: Option<(Arc<Jwks>, Instant)>,
    ultima_busca: Option<Instant>,
}

/// Cache do JWKS.
pub struct JwksCache {
    source: Arc<dyn JwksSource>,
    timing: JwksTiming,
    estado: Mutex<Estado>,
}

impl JwksCache {
    /// Cache vazio.
    #[must_use]
    pub fn new(source: Arc<dyn JwksSource>, timing: JwksTiming) -> Self {
        Self {
            source,
            timing,
            estado: Mutex::new(Estado {
                jwks: None,
                ultima_busca: None,
            }),
        }
    }

    async fn buscar(&self, est: &mut Estado) -> Result<(), JwtError> {
        est.ultima_busca = Some(Instant::now());
        let json = self.source.fetch().await.map_err(JwtError::Jwks)?;
        let jwks = Jwks::from_json(&json)?;
        est.jwks = Some((Arc::new(jwks), Instant::now()));
        Ok(())
    }

    async fn atual(&self, forcar: bool) -> Result<Arc<Jwks>, JwtError> {
        let mut est = self.estado.lock().await;
        let vencido = est
            .jwks
            .as_ref()
            .is_none_or(|(_, quando)| quando.elapsed() > self.timing.ttl);
        let pode_forcar = est
            .ultima_busca
            .is_none_or(|q| q.elapsed() >= self.timing.min_refresh);
        // Toda busca, vencida ou forçada, respeita `min_refresh`: com o Keycloak fora,
        // as requisições não viram uma rajada de buscas.
        if pode_forcar && (vencido || forcar) {
            let resultado = self.buscar(&mut est).await;
            if let Err(e) = resultado {
                // Busca falhou: o conjunto anterior vale até `max_stale`.
                return match &est.jwks {
                    Some((j, quando)) if quando.elapsed() <= self.timing.max_stale => Ok(j.clone()),
                    _ => Err(e),
                };
            }
        }
        match &est.jwks {
            Some((j, quando)) if quando.elapsed() <= self.timing.max_stale => Ok(j.clone()),
            _ => Err(JwtError::Jwks("sem JWKS válido".into())),
        }
    }

    /// Valida o token pelo JWKS em cache.
    ///
    /// # Errors
    ///
    /// [`JwtError`] com o motivo da recusa.
    pub async fn verify(
        &self,
        token: &str,
        val: &Validation,
        now: u64,
    ) -> Result<VerifiedClaims, JwtError> {
        let jwks = self.atual(false).await?;
        match verify(token, &jwks, val, now) {
            Err(JwtError::UnknownKey(_)) => {
                let jwks = self.atual(true).await?;
                verify(token, &jwks, val, now)
            }
            outro => outro,
        }
    }
}
