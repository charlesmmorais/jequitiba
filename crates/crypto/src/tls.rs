//! TLS interno do Jequitibá (ADRs 0040 e 0044; seção 11).
//!
//! - Provedor **só** aws-lc-rs (o `ring` não tem pós-quântico, V-36), TLS 1.3 apenas e
//!   troca de chaves **só** `X25519MLKEM768`: cliente que não oferece o híbrido é
//!   recusado (sem *fallback* clássico nas portas internas, ADR 0044, decisão 2).
//! - mTLS com identidade SPIFFE: o verificador do webpki confere a cadeia, e uma camada
//!   a mais exige que o ID SPIFFE do outro lado esteja numa lista fechada. O mesmo código
//!   serve à CA de desenvolvimento do `compose` e ao SPIRE do `kind` (ADR 0040).
//! - O cliente confere também o nome DNS do servidor (webpki). SVID do SPIRE sem SAN DNS
//!   falharia: decidir antes da F12 (P-46).
//! - Certificados de autenticação continuam clássicos (ECDSA P-256), como o ADR 0044 prevê
//!   até haver ML-DSA na PKI web.

use std::path::Path;
use std::sync::Arc;

use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::server::WebPkiClientVerifier;
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    ClientConfig, DigitallySignedStruct, DistinguishedName, RootCertStore, ServerConfig,
    SignatureScheme,
};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};

use crate::spiffe::SpiffeId;

/// Nome do único grupo de troca de chaves aceito.
pub const KX_GROUP: &str = "X25519MLKEM768";

/// Provedor criptográfico do TLS interno: aws-lc-rs, só `X25519MLKEM768`.
#[must_use]
pub fn provider() -> Arc<CryptoProvider> {
    let base = aws_lc_rs::default_provider();
    // Defesa em profundidade: só suítes de TLS 1.3, mesmo que alguma dependência ligue a
    // feature `tls12` do rustls.
    let cipher_suites = base
        .cipher_suites
        .iter()
        .copied()
        .filter(|s| s.version() == &rustls::version::TLS13)
        .collect();
    Arc::new(CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519MLKEM768],
        cipher_suites,
        ..base
    })
}

/// Certificado (com a cadeia) e chave privada de um serviço.
pub struct Identity {
    chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
}

impl Identity {
    /// Lê certificado e chave em PEM.
    ///
    /// # Errors
    ///
    /// [`TlsError::Pem`] se algum arquivo não ler ou não tiver o conteúdo esperado.
    pub fn from_pem_files(cert: &Path, key: &Path) -> Result<Self, TlsError> {
        let chain = CertificateDer::pem_file_iter(cert)
            .map_err(|e| TlsError::Pem(format!("{}: {e}", cert.display())))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| TlsError::Pem(format!("{}: {e}", cert.display())))?;
        if chain.is_empty() {
            return Err(TlsError::Pem(format!(
                "{}: nenhum certificado",
                cert.display()
            )));
        }
        let key = PrivateKeyDer::from_pem_file(key)
            .map_err(|e| TlsError::Pem(format!("{}: {e}", key.display())))?;
        Ok(Self { chain, key })
    }

    /// Identidade SPIFFE do próprio certificado.
    ///
    /// # Errors
    ///
    /// [`TlsError::Spiffe`] se o certificado não tiver identidade SPIFFE válida.
    pub fn spiffe_id(&self) -> Result<SpiffeId, TlsError> {
        SpiffeId::from_certificate_der(&self.chain[0]).map_err(|e| TlsError::Spiffe(e.to_string()))
    }
}

/// Lê as raízes de confiança (CA) em PEM.
///
/// # Errors
///
/// [`TlsError::Pem`] se o arquivo não ler ou não tiver certificados.
pub fn roots_from_pem_file(ca: &Path) -> Result<Arc<RootCertStore>, TlsError> {
    let mut roots = RootCertStore::empty();
    for c in CertificateDer::pem_file_iter(ca)
        .map_err(|e| TlsError::Pem(format!("{}: {e}", ca.display())))?
    {
        let c = c.map_err(|e| TlsError::Pem(format!("{}: {e}", ca.display())))?;
        roots
            .add(c)
            .map_err(|e| TlsError::Pem(format!("{}: {e}", ca.display())))?;
    }
    if roots.is_empty() {
        return Err(TlsError::Pem(format!("{}: nenhuma raiz", ca.display())));
    }
    Ok(Arc::new(roots))
}

/// Configuração de servidor com mTLS obrigatório: o cliente precisa de certificado da
/// CA e de identidade SPIFFE em `allowed`.
///
/// # Errors
///
/// [`TlsError::Config`] se a configuração for recusada pelo rustls; [`TlsError::Spiffe`]
/// se `allowed` estiver vazia.
pub fn server_config(
    identity: Identity,
    roots: Arc<RootCertStore>,
    allowed: Vec<SpiffeId>,
) -> Result<Arc<ServerConfig>, TlsError> {
    if allowed.is_empty() {
        return Err(TlsError::Spiffe(
            "lista de identidades permitidas vazia".into(),
        ));
    }
    let prov = provider();
    let inner = WebPkiClientVerifier::builder_with_provider(roots, prov.clone())
        .build()
        .map_err(|e| TlsError::Config(e.to_string()))?;
    let verifier = Arc::new(SpiffeClientVerifier { inner, allowed });
    let cfg = ServerConfig::builder_with_provider(prov)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| TlsError::Config(e.to_string()))?
        .with_client_cert_verifier(verifier)
        .with_single_cert(identity.chain, identity.key)
        .map_err(|e| TlsError::Config(e.to_string()))?;
    Ok(Arc::new(cfg))
}

/// Conexão TLS de servidor já aceita, com a identidade SPIFFE do cliente.
pub type ServerStream = tokio_rustls::server::TlsStream<tokio::net::TcpStream>;

/// Servidor TLS interno com mTLS obrigatório (configuração de [`server_config`]). Quem
/// chama não vê o rustls (ADR 0044).
#[derive(Clone)]
pub struct Acceptor {
    inner: tokio_rustls::TlsAcceptor,
}

impl Acceptor {
    /// Servidor que só aceita clientes da CA com identidade SPIFFE em `allowed`.
    ///
    /// # Errors
    ///
    /// Os de [`server_config`].
    pub fn new(
        identity: Identity,
        roots: Arc<RootCertStore>,
        allowed: Vec<SpiffeId>,
    ) -> Result<Self, TlsError> {
        Ok(Self {
            inner: tokio_rustls::TlsAcceptor::from(server_config(identity, roots, allowed)?),
        })
    }

    /// Faz o *handshake* e devolve a conexão com a identidade SPIFFE do cliente.
    ///
    /// # Errors
    ///
    /// [`TlsError::Connect`] se o *handshake* falhar (sem certificado, identidade fora da
    /// lista, sem o grupo híbrido); [`TlsError::Spiffe`] sem identidade legível.
    pub async fn accept(
        &self,
        tcp: tokio::net::TcpStream,
    ) -> Result<(ServerStream, SpiffeId), TlsError> {
        let stream = self
            .inner
            .accept(tcp)
            .await
            .map_err(|e| TlsError::Connect(e.to_string()))?;
        let id = peer_spiffe_id(stream.get_ref().1.peer_certificates())?;
        Ok((stream, id))
    }
}

/// Configuração de cliente: confere a cadeia e o nome DNS do servidor (webpki) e exige
/// a identidade SPIFFE `expected_server`. Com `identity`, apresenta certificado (mTLS).
///
/// # Errors
///
/// [`TlsError::Config`] se a configuração for recusada pelo rustls.
pub fn client_config(
    identity: Option<Identity>,
    roots: Arc<RootCertStore>,
    expected_server: SpiffeId,
) -> Result<Arc<ClientConfig>, TlsError> {
    let prov = provider();
    let inner = WebPkiServerVerifier::builder_with_provider(roots, prov.clone())
        .build()
        .map_err(|e| TlsError::Config(e.to_string()))?;
    let verifier = Arc::new(SpiffeServerVerifier {
        inner,
        expected: expected_server,
    });
    let base = ClientConfig::builder_with_provider(prov)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| TlsError::Config(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(verifier);
    let cfg = match identity {
        Some(id) => base
            .with_client_auth_cert(id.chain, id.key)
            .map_err(|e| TlsError::Config(e.to_string()))?,
        None => base.with_no_client_auth(),
    };
    Ok(Arc::new(cfg))
}

/// Identidade SPIFFE do outro lado, depois do *handshake* (certificado já verificado).
///
/// # Errors
///
/// [`TlsError::Spiffe`] se não houver certificado ou identidade válida.
pub fn peer_spiffe_id(
    peer_certificates: Option<&[CertificateDer<'_>]>,
) -> Result<SpiffeId, TlsError> {
    let cert = peer_certificates
        .and_then(<[_]>::first)
        .ok_or_else(|| TlsError::Spiffe("sem certificado do outro lado".into()))?;
    SpiffeId::from_certificate_der(cert).map_err(|e| TlsError::Spiffe(e.to_string()))
}

fn exige_permitida(cert: &CertificateDer<'_>, allowed: &[SpiffeId]) -> Result<(), rustls::Error> {
    let id = SpiffeId::from_certificate_der(cert)
        .map_err(|e| rustls::Error::General(format!("identidade SPIFFE: {e}")))?;
    if allowed.contains(&id) {
        Ok(())
    } else {
        Err(rustls::Error::General(format!(
            "identidade SPIFFE não permitida: {id}"
        )))
    }
}

#[derive(Debug)]
struct SpiffeClientVerifier {
    inner: Arc<dyn ClientCertVerifier>,
    allowed: Vec<SpiffeId>,
}

impl ClientCertVerifier for SpiffeClientVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.inner.root_hint_subjects()
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        let ok = self
            .inner
            .verify_client_cert(end_entity, intermediates, now)?;
        exige_permitida(end_entity, &self.allowed)?;
        Ok(ok)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }

    fn client_auth_mandatory(&self) -> bool {
        true
    }
}

#[derive(Debug)]
struct SpiffeServerVerifier {
    inner: Arc<WebPkiServerVerifier>,
    expected: SpiffeId,
}

impl ServerCertVerifier for SpiffeServerVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let ok = self.inner.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        )?;
        exige_permitida(end_entity, std::slice::from_ref(&self.expected))?;
        Ok(ok)
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// Conexão TLS de cliente pronta para uso (TLS 1.3, só `X25519MLKEM768`).
pub type ClientStream = tokio_rustls::client::TlsStream<tokio::net::TcpStream>;

/// Cliente TLS interno: abre conexões com a configuração de [`client_config`]. Quem
/// chama não vê o rustls (ADR 0044: TLS só pelo `crates/crypto`).
#[derive(Clone)]
pub struct Connector {
    inner: tokio_rustls::TlsConnector,
}

impl Connector {
    /// Cliente que confere a cadeia, o nome DNS e a identidade SPIFFE `expected_server`;
    /// com `identity`, apresenta certificado (mTLS).
    ///
    /// # Errors
    ///
    /// [`TlsError::Config`] se a configuração for recusada pelo rustls.
    pub fn new(
        identity: Option<Identity>,
        roots: Arc<RootCertStore>,
        expected_server: SpiffeId,
    ) -> Result<Self, TlsError> {
        let cfg = client_config(identity, roots, expected_server)?;
        Ok(Self {
            inner: tokio_rustls::TlsConnector::from(cfg),
        })
    }

    /// Abre TCP com `host:port` e faz o *handshake*, conferindo o certificado contra
    /// `server_name` (nome DNS).
    ///
    /// # Errors
    ///
    /// [`TlsError::Config`] para nome inválido; [`TlsError::Connect`] para falha de rede
    /// ou de *handshake* (inclusive servidor sem o grupo híbrido).
    pub async fn connect(
        &self,
        host: &str,
        port: u16,
        server_name: &str,
    ) -> Result<ClientStream, TlsError> {
        let name = ServerName::try_from(server_name.to_owned())
            .map_err(|e| TlsError::Config(format!("nome do servidor: {e}")))?;
        let tcp = tokio::net::TcpStream::connect((host, port))
            .await
            .map_err(|e| TlsError::Connect(e.to_string()))?;
        tcp.set_nodelay(true)
            .map_err(|e| TlsError::Connect(e.to_string()))?;
        self.inner
            .connect(name, tcp)
            .await
            .map_err(|e| TlsError::Connect(e.to_string()))
    }
}

/// Erro de configuração TLS.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TlsError {
    /// Arquivo PEM ilegível ou vazio.
    #[error("PEM: {0}")]
    Pem(String),
    /// Configuração recusada pelo rustls.
    #[error("configuração TLS: {0}")]
    Config(String),
    /// Identidade SPIFFE ausente ou inválida.
    #[error("SPIFFE: {0}")]
    Spiffe(String),
    /// Conexão ou *handshake* recusados.
    #[error("conexão TLS: {0}")]
    Connect(String),
}

#[cfg(test)]
mod tests {
    use super::{KX_GROUP, provider};

    #[test]
    fn adr_0044_provedor_so_tls13_e_so_o_grupo_hibrido() {
        let p = provider();
        assert_ne!(p.cipher_suites.len(), 0);
        for s in &p.cipher_suites {
            assert_eq!(s.version(), &rustls::version::TLS13, "{:?}", s.suite());
        }
        let grupos: Vec<rustls::NamedGroup> = p.kx_groups.iter().map(|g| g.name()).collect();
        assert_eq!(grupos, [rustls::NamedGroup::X25519MLKEM768]);
        assert_eq!(format!("{:?}", grupos[0]), KX_GROUP);
    }
}
