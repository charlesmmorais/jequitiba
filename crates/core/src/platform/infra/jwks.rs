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
use tokio::sync::{Mutex, RwLock};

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

/// Cache do JWKS. O conjunto atual fica num `RwLock` lido sem espera; a busca roda
/// fora dele, uma por vez (`busca`), e as requisições com `kid` conhecido seguem com o
/// conjunto atual enquanto ela acontece.
pub struct JwksCache {
    source: Arc<dyn JwksSource>,
    timing: JwksTiming,
    atual: RwLock<Option<(Arc<Jwks>, Instant)>>,
    /// Instante da última busca; o lock garante uma busca por vez.
    busca: Mutex<Option<Instant>>,
}

impl JwksCache {
    /// Cache vazio.
    #[must_use]
    pub fn new(source: Arc<dyn JwksSource>, timing: JwksTiming) -> Self {
        Self {
            source,
            timing,
            atual: RwLock::new(None),
            busca: Mutex::new(None),
        }
    }

    async fn conjunto(&self) -> Option<(Arc<Jwks>, Instant)> {
        self.atual.read().await.clone()
    }

    fn utilizavel(&self, c: Option<&(Arc<Jwks>, Instant)>) -> Option<Arc<Jwks>> {
        c.filter(|(_, quando)| quando.elapsed() <= self.timing.max_stale)
            .map(|(j, _)| j.clone())
    }

    /// Busca nova, se permitida por `min_refresh`. Sem esperar a busca de outra
    /// requisição quando já há conjunto utilizável.
    async fn renovar(&self) -> Result<(), JwtError> {
        let tem_utilizavel = self.utilizavel(self.conjunto().await.as_ref()).is_some();
        let mut ultima = if tem_utilizavel {
            match self.busca.try_lock() {
                Ok(g) => g,
                // Outra requisição já está buscando: segue com o conjunto atual.
                Err(_) => return Ok(()),
            }
        } else {
            self.busca.lock().await
        };
        if ultima.is_some_and(|q| q.elapsed() < self.timing.min_refresh) {
            return Ok(());
        }
        *ultima = Some(Instant::now());
        let json = self.source.fetch().await.map_err(JwtError::Jwks)?;
        let jwks = Jwks::from_json(&json)?;
        *self.atual.write().await = Some((Arc::new(jwks), Instant::now()));
        Ok(())
    }

    async fn atual(&self, forcar: bool) -> Result<Arc<Jwks>, JwtError> {
        let c = self.conjunto().await;
        let vencido = c
            .as_ref()
            .is_none_or(|(_, quando)| quando.elapsed() > self.timing.ttl);
        if vencido || forcar {
            let r = self.renovar().await;
            // Busca falhou: o conjunto anterior vale até `max_stale`.
            if let Err(e) = r {
                return self.utilizavel(self.conjunto().await.as_ref()).ok_or(e);
            }
        }
        self.utilizavel(self.conjunto().await.as_ref())
            .ok_or_else(|| JwtError::Jwks("sem JWKS válido".into()))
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use jequitiba_crypto::jwt::{JwtError, Validation};

    use super::{FetchResult, JwksCache, JwksSource, JwksTiming};

    /// Fonte que conta as buscas e falha depois da primeira, se pedido.
    struct Contadora {
        buscas: AtomicUsize,
        falha_depois: bool,
    }

    const JWKS: &str = r#"{"keys":[{"kid":"k1","kty":"RSA","n":"AQAB","e":"AQAB"}]}"#;

    impl JwksSource for Contadora {
        fn fetch(
            &self,
        ) -> std::pin::Pin<Box<dyn std::future::Future<Output = FetchResult> + Send + '_>> {
            let n = self.buscas.fetch_add(1, Ordering::SeqCst);
            let falha = self.falha_depois && n > 0;
            Box::pin(async move {
                if falha {
                    Err("keycloak fora".into())
                } else {
                    Ok(JWKS.to_owned())
                }
            })
        }
    }

    fn val() -> Validation {
        Validation {
            issuer: "i".into(),
            audience: "a".into(),
            leeway_secs: 0,
            token_type: "Bearer".into(),
        }
    }

    /// Token com `kid` arbitrário (a assinatura não chega a ser conferida).
    fn token(kid: &str) -> String {
        fn b64(texto: &str) -> String {
            const T: &[u8; 64] =
                b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
            let mut o = String::new();
            for c in texto.as_bytes().chunks(3) {
                let mut n = [0u8; 3];
                n[..c.len()].copy_from_slice(c);
                let v = (u32::from(n[0]) << 16) | (u32::from(n[1]) << 8) | u32::from(n[2]);
                for i in 0..=c.len() {
                    o.push(char::from(T[((v >> (18 - 6 * i)) & 63) as usize]));
                }
            }
            o
        }
        format!(
            "{}.{}.AAAA",
            b64(&format!(r#"{{"alg":"RS256","kid":"{kid}"}}"#)),
            b64("{}")
        )
    }

    #[tokio::test]
    async fn adr_0001_kid_inventado_nao_vira_rajada_de_buscas() {
        let fonte = Arc::new(Contadora {
            buscas: AtomicUsize::new(0),
            falha_depois: false,
        });
        let cache = JwksCache::new(fonte.clone(), JwksTiming::default());
        for i in 0..50 {
            let r = cache
                .verify(&token(&format!("inventado-{i}")), &val(), 0)
                .await;
            assert!(matches!(r, Err(JwtError::UnknownKey(_))), "{r:?}");
        }
        assert_eq!(fonte.buscas.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn adr_0001_keycloak_fora_usa_o_conjunto_anterior_ate_o_limite() {
        let fonte = Arc::new(Contadora {
            buscas: AtomicUsize::new(0),
            falha_depois: true,
        });
        let timing = JwksTiming {
            ttl: Duration::ZERO,
            min_refresh: Duration::ZERO,
            max_stale: Duration::from_millis(300),
        };
        let cache = JwksCache::new(fonte, timing);
        // Primeira busca dá certo; as seguintes falham, mas o conjunto anterior vale.
        let r = cache.verify(&token("k1"), &val(), 0).await;
        assert!(!matches!(r, Err(JwtError::Jwks(_))), "{r:?}");
        let r = cache.verify(&token("k1"), &val(), 0).await;
        assert!(!matches!(r, Err(JwtError::Jwks(_))), "{r:?}");
        tokio::time::sleep(Duration::from_millis(400)).await;
        let r = cache.verify(&token("k1"), &val(), 0).await;
        assert!(
            matches!(r, Err(JwtError::Jwks(_))),
            "falha fechada depois de max_stale: {r:?}"
        );
    }
}
