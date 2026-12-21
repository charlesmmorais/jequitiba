//! Cliente HTTPS mínimo para os serviços internos (S3, JWKS do Keycloak): HTTP/1.1 pelo
//! `hyper`, TLS 1.3 só `X25519MLKEM768` pelo `crypto::tls::Connector` (ADR 0044), corpo
//! limitado e tempo máximo por pedido. Uma conexão por pedido.

use std::time::Duration;

use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper_util::rt::TokioIo;
use jequitiba_crypto::tls::Connector;

/// Resposta HTTP já lida.
#[derive(Debug)]
pub struct HttpResponse {
    /// Código HTTP.
    pub status: u16,
    headers: Vec<(String, String)>,
    /// Corpo.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Primeiro valor do cabeçalho (nome sem distinção de caixa).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Servidor de destino.
pub struct Target<'a> {
    /// Endereço (nome ou IP).
    pub host: &'a str,
    /// Porta.
    pub port: u16,
    /// Nome DNS esperado no certificado.
    pub server_name: &'a str,
}

struct AbortaAoSair<T>(tokio::task::JoinHandle<T>);

impl<T> Drop for AbortaAoSair<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Envia `req` e lê a resposta inteira (até `max_body` bytes) em até `timeout`.
///
/// # Errors
///
/// Texto do erro de rede, TLS, protocolo, tamanho ou tempo.
pub async fn send(
    tls: &Connector,
    target: &Target<'_>,
    req: hyper::Request<Full<Bytes>>,
    max_body: usize,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let t = |e: &dyn std::fmt::Display| e.to_string();
    let fut = async {
        let stream = tls
            .connect(target.host, target.port, target.server_name)
            .await
            .map_err(|e| t(&e))?;
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|e| t(&e))?;
        // Aborta a tarefa da conexão em qualquer saída, inclusive no tempo esgotado.
        let _conexao = AbortaAoSair(tokio::spawn(conn));
        let resp = sender.send_request(req).await.map_err(|e| t(&e))?;
        let status = resp.status().as_u16();
        let headers = resp
            .headers()
            .iter()
            .filter_map(|(k, v)| Some((k.as_str().to_owned(), v.to_str().ok()?.to_owned())))
            .collect();
        let body = Limited::new(resp.into_body(), max_body)
            .collect()
            .await
            .map_err(|e| t(&e))?
            .to_bytes()
            .to_vec();
        drop(sender);
        Ok(HttpResponse {
            status,
            headers,
            body,
        })
    };
    tokio::time::timeout(timeout, fut)
        .await
        .map_err(|_| "tempo esgotado".to_owned())?
}

/// Busca o JWKS do Keycloak por HTTPS (`GET path`).
pub struct HttpsJwksSource {
    /// Cliente TLS (mTLS com a identidade do `core`).
    pub tls: Connector,
    /// Endereço.
    pub host: String,
    /// Porta.
    pub port: u16,
    /// Nome DNS esperado.
    pub server_name: String,
    /// Caminho, por exemplo `/realms/jequitiba/protocol/openid-connect/certs`.
    pub path: String,
    /// Tempo máximo da busca.
    pub timeout: Duration,
}

impl crate::platform::infra::jwks::JwksSource for HttpsJwksSource {
    fn fetch(
        &self,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = crate::platform::infra::jwks::FetchResult> + Send + '_,
        >,
    > {
        Box::pin(async move {
            let host = if self.port == 443 {
                self.host.clone()
            } else {
                format!("{}:{}", self.host, self.port)
            };
            let req = hyper::Request::builder()
                .method("GET")
                .uri(self.path.as_str())
                .header("host", host)
                .header("accept", "application/json")
                .body(Full::new(Bytes::new()))
                .map_err(|e| e.to_string())?;
            let r = send(
                &self.tls,
                &Target {
                    host: &self.host,
                    port: self.port,
                    server_name: &self.server_name,
                },
                req,
                256 * 1024,
                self.timeout,
            )
            .await?;
            if r.status != 200 {
                return Err(format!("JWKS: HTTP {}", r.status));
            }
            String::from_utf8(r.body).map_err(|_| "JWKS fora de UTF-8".to_owned())
        })
    }
}
