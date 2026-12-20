//! TLS interno (ADRs 0040 e 0044): *handshakes* reais em 127.0.0.1 com certificados de
//! teste gerados pelo `openssl` num diretório temporário (dados sintéticos).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::thread;

use jequitiba_crypto::spiffe::SpiffeId;
use jequitiba_crypto::tls::{
    Identity, KX_GROUP, client_config, peer_spiffe_id, roots_from_pem_file, server_config,
};
use rustls::crypto::{CryptoProvider, aws_lc_rs};
use rustls::{ClientConfig, ClientConnection, ServerConfig, ServerConnection, StreamOwned};
use rustls_pki_types::ServerName;

struct Pki {
    dir: PathBuf,
}

impl Pki {
    fn new() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("relógio")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("jequitiba-tls-{}-{n}", std::process::id()));
        std::fs::create_dir(&dir).expect("temporário novo");
        let pki = Self { dir };
        pki.ca("ca");
        pki.ca("outra-ca");
        pki
    }

    fn openssl(&self, args: &[&str]) {
        let s = Command::new("openssl")
            .args(args)
            .current_dir(&self.dir)
            .output()
            .expect("openssl no PATH");
        assert!(
            s.status.success(),
            "openssl {args:?}: {}",
            String::from_utf8_lossy(&s.stderr)
        );
    }

    fn ca(&self, nome: &str) {
        self.openssl(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            &format!("{nome}.key"),
        ]);
        self.openssl(&[
            "req",
            "-x509",
            "-new",
            "-key",
            &format!("{nome}.key"),
            "-sha256",
            "-days",
            "1",
            "-subj",
            &format!("/CN={nome} de teste"),
            "-addext",
            "basicConstraints=critical,CA:TRUE,pathlen:0",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
            "-out",
            &format!("{nome}.crt"),
        ]);
    }

    /// Certificado de serviço com `spiffe://jequitiba.teste/<id>` e DNS `<nome>.teste`.
    fn servico(&self, nome: &str, spiffe: &str, ca: &str) -> Identity {
        self.certificado(
            nome,
            &format!("URI:spiffe://jequitiba.teste/{spiffe},DNS:{nome}.teste"),
            "serverAuth,clientAuth",
            ca,
        )
    }

    /// Certificado com SAN e EKU arbitrários (casos negativos).
    fn certificado(&self, nome: &str, san: &str, eku: &str, ca: &str) -> Identity {
        let ext = self.dir.join(format!("{nome}.ext"));
        std::fs::write(
            &ext,
            format!(
                "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n\
                 extendedKeyUsage={eku}\nsubjectAltName={san}\n"
            ),
        )
        .expect("ext");
        self.openssl(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            &format!("{nome}.key0"),
        ]);
        // PKCS#8, o formato que o rustls-pki-types lê como PrivateKeyDer.
        self.openssl(&[
            "pkcs8",
            "-topk8",
            "-nocrypt",
            "-in",
            &format!("{nome}.key0"),
            "-out",
            &format!("{nome}.key"),
        ]);
        self.openssl(&[
            "req",
            "-new",
            "-key",
            &format!("{nome}.key"),
            "-subj",
            &format!("/CN={nome}"),
            "-out",
            &format!("{nome}.csr"),
        ]);
        self.openssl(&[
            "x509",
            "-req",
            "-in",
            &format!("{nome}.csr"),
            "-CA",
            &format!("{ca}.crt"),
            "-CAkey",
            &format!("{ca}.key"),
            "-CAcreateserial",
            "-days",
            "1",
            "-sha256",
            "-extfile",
            &format!("{nome}.ext"),
            "-out",
            &format!("{nome}.crt"),
        ]);
        Identity::from_pem_files(
            &self.dir.join(format!("{nome}.crt")),
            &self.dir.join(format!("{nome}.key")),
        )
        .expect("identidade")
    }

    fn ca_path(&self) -> PathBuf {
        self.dir.join("ca.crt")
    }
}

impl Drop for Pki {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn id(s: &str) -> SpiffeId {
    SpiffeId::parse(&format!("spiffe://jequitiba.teste/{s}")).expect("spiffe")
}

/// Resultado do servidor: (identidade SPIFFE do cliente, grupo negociado) ou erro.
type ResultadoServidor = Result<(String, String), String>;

/// Sobe um servidor de um só pedido; devolve o endereço e o resultado do servidor
/// (identidade SPIFFE do cliente e grupo negociado, ou o erro).
fn servidor(cfg: Arc<ServerConfig>) -> (String, thread::JoinHandle<ResultadoServidor>) {
    let l = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = l.local_addr().expect("addr").to_string();
    let h = thread::spawn(move || {
        let (sock, _) = l.accept().map_err(|e| e.to_string())?;
        let conn = ServerConnection::new(cfg).map_err(|e| e.to_string())?;
        let mut s = StreamOwned::new(conn, sock);
        let mut buf = [0u8; 4];
        s.read_exact(&mut buf).map_err(|e| e.to_string())?;
        let peer = peer_spiffe_id(s.conn.peer_certificates()).map_err(|e| e.to_string())?;
        let grupo = s
            .conn
            .negotiated_key_exchange_group()
            .map_or_default(|g| format!("{:?}", g.name()));
        s.write_all(b"pong").map_err(|e| e.to_string())?;
        Ok((peer.to_string(), grupo))
    });
    (addr, h)
}

fn cliente(addr: &str, cfg: Arc<ClientConfig>, nome: &str) -> Result<String, String> {
    let sock = TcpStream::connect(addr).map_err(|e| e.to_string())?;
    let nome = ServerName::try_from(nome.to_owned()).map_err(|e| e.to_string())?;
    let conn = ClientConnection::new(cfg, nome).map_err(|e| e.to_string())?;
    let mut s = StreamOwned::new(conn, sock);
    s.write_all(b"ping").map_err(|e| e.to_string())?;
    let mut buf = [0u8; 4];
    s.read_exact(&mut buf).map_err(|e| e.to_string())?;
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn cfg_servidor(pki: &Pki, permitidos: &[&str]) -> Arc<ServerConfig> {
    server_config(
        pki.servico("core", "core", "ca"),
        roots_from_pem_file(&pki.ca_path()).expect("raízes"),
        permitidos.iter().map(|p| id(p)).collect(),
    )
    .expect("servidor")
}

fn cfg_cliente(pki: &Pki, nome: &str, ca: &str, esperado: &str) -> Arc<ClientConfig> {
    client_config(
        Some(pki.servico(nome, nome, ca)),
        roots_from_pem_file(&pki.ca_path()).expect("raízes"),
        id(esperado),
    )
    .expect("cliente")
}

#[test]
fn adr_0044_handshake_hibrido_com_mtls_spiffe() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    let r = cliente(
        &addr,
        cfg_cliente(&pki, "envoy", "ca", "core"),
        "core.teste",
    );
    assert_eq!(r.as_deref(), Ok("pong"));
    let (peer, grupo) = h.join().expect("thread").expect("servidor");
    assert_eq!(
        peer, "spiffe://jequitiba.teste/envoy",
        "o servidor sabe quem conectou"
    );
    assert!(grupo.contains(KX_GROUP), "grupo negociado: {grupo}");
}

#[test]
fn adr_0044_cliente_so_classico_e_recusado() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    // Cliente comum do rustls, mas só com X25519 (sem o híbrido).
    let prov = Arc::new(CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519],
        ..aws_lc_rs::default_provider()
    });
    let mut roots = rustls::RootCertStore::empty();
    for c in rustls_pki_types::pem::PemObject::pem_file_iter(pki.ca_path()).expect("ca") {
        roots.add(c.expect("cert")).expect("raiz");
    }
    // Mesmo certificado permitido (envoy) e mesma CA do cliente válido: a única
    // diferença é a troca de chaves, então a recusa só pode vir dela.
    drop(pki.servico("envoy", "envoy", "ca"));
    let cadeia: Vec<_> = rustls_pki_types::pem::PemObject::pem_file_iter(pki.dir.join("envoy.crt"))
        .expect("crt")
        .collect::<Result<_, _>>()
        .expect("cadeia");
    let chave =
        rustls_pki_types::pem::PemObject::from_pem_file(pki.dir.join("envoy.key")).expect("chave");
    let cfg = ClientConfig::builder_with_provider(prov)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .expect("versões")
        .with_root_certificates(roots)
        .with_client_auth_cert(cadeia, chave)
        .expect("mTLS");
    assert!(cliente(&addr, Arc::new(cfg), "core.teste").is_err());
    let erro = h
        .join()
        .expect("thread")
        .expect_err("servidor deveria recusar");
    assert!(erro.contains("NoKxGroupsInCommon"), "{erro}");
}

#[test]
fn adr_0040_cliente_sem_certificado_e_recusado() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    let cfg = client_config(
        None,
        roots_from_pem_file(&pki.ca_path()).expect("raízes"),
        id("core"),
    )
    .expect("cliente");
    assert!(cliente(&addr, cfg, "core.teste").is_err());
    let erro = h
        .join()
        .expect("thread")
        .expect_err("servidor deveria recusar");
    assert!(erro.contains("peer sent no certificates"), "{erro}");
}

#[test]
fn adr_0040_identidade_fora_da_lista_e_recusada() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    assert!(
        cliente(
            &addr,
            cfg_cliente(&pki, "intruso", "ca", "core"),
            "core.teste"
        )
        .is_err()
    );
    let erro = h
        .join()
        .expect("thread")
        .expect_err("servidor deveria recusar");
    assert!(erro.contains("não permitida"), "{erro}");
}

#[test]
fn adr_0040_servidor_com_identidade_inesperada_e_recusado() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    // O cliente espera falar com `valkey`, mas o servidor é `core`.
    let r = cliente(
        &addr,
        cfg_cliente(&pki, "envoy", "ca", "valkey"),
        "core.teste",
    );
    let erro = r.expect_err("cliente deveria recusar");
    assert!(erro.contains("não permitida"), "{erro}");
    let _ = h.join();
}

#[test]
fn adr_0040_certificado_de_outra_ca_e_recusado() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    assert!(
        cliente(
            &addr,
            cfg_cliente(&pki, "envoy", "outra-ca", "core"),
            "core.teste"
        )
        .is_err()
    );
    let erro = h
        .join()
        .expect("thread")
        .expect_err("servidor deveria recusar");
    assert!(erro.contains("UnknownIssuer"), "{erro}");
}

#[test]
fn adr_0040_lista_vazia_e_pem_invalido_sao_recusados() {
    let pki = Pki::new();
    let raizes = roots_from_pem_file(&pki.ca_path()).expect("raízes");
    assert!(server_config(pki.servico("core", "core", "ca"), raizes, vec![]).is_err());
    let vazio = pki.dir.join("vazio.pem");
    std::fs::write(&vazio, "").expect("escrita");
    assert!(roots_from_pem_file(&vazio).is_err());
    assert!(Identity::from_pem_files(&vazio, &vazio).is_err());
    let _: &Path = &pki.dir;
}

fn der(pki: &Pki, nome: &str) -> Vec<u8> {
    let c = rustls_pki_types::pem::PemObject::pem_file_iter(pki.dir.join(format!("{nome}.crt")))
        .expect("crt")
        .next()
        .expect("um certificado")
        .expect("pem");
    let d: rustls_pki_types::CertificateDer<'static> = c;
    d.to_vec()
}

#[test]
fn adr_0040_svid_exige_exatamente_um_san_uri_spiffe() {
    use jequitiba_crypto::spiffe::SpiffeError;
    let pki = Pki::new();
    let casos = [
        (
            "dois",
            "URI:spiffe://jequitiba.teste/a,URI:spiffe://jequitiba.teste/b",
            "Multiple",
        ),
        ("so-dns", "DNS:so-dns.teste", "Missing"),
        (
            "misto",
            "URI:spiffe://jequitiba.teste/envoy,URI:https://exemplo.teste/x",
            "Multiple",
        ),
        ("maiusculo", "URI:SPIFFE://jequitiba.teste/core", "Invalid"),
    ];
    for (nome, san, esperado) in casos {
        drop(pki.certificado(nome, san, "serverAuth,clientAuth", "ca"));
        let r = SpiffeId::from_certificate_der(&der(&pki, nome));
        let obtido = match &r {
            Err(SpiffeError::Multiple) => "Multiple",
            Err(SpiffeError::Missing) => "Missing",
            Err(SpiffeError::Invalid(_)) => "Invalid",
            _ => "outro",
        };
        assert_eq!(obtido, esperado, "{nome}: {r:?}");
    }
    drop(pki.servico("ok", "core", "ca"));
    assert_eq!(
        SpiffeId::from_certificate_der(&der(&pki, "ok")).map(|i| i.to_string()),
        Ok("spiffe://jequitiba.teste/core".to_owned())
    );
}

#[test]
fn adr_0040_certificado_de_cliente_sem_eku_client_auth_e_recusado() {
    let pki = Pki::new();
    let (addr, h) = servidor(cfg_servidor(&pki, &["envoy"]));
    let id_cliente = pki.certificado(
        "envoy",
        "URI:spiffe://jequitiba.teste/envoy,DNS:envoy.teste",
        "serverAuth",
        "ca",
    );
    let cfg = client_config(
        Some(id_cliente),
        roots_from_pem_file(&pki.ca_path()).expect("raízes"),
        id("core"),
    )
    .expect("cliente");
    assert!(cliente(&addr, cfg, "core.teste").is_err());
    let erro = h
        .join()
        .expect("thread")
        .expect_err("servidor deveria recusar");
    assert!(erro.contains("client authentication"), "{erro}");
}
