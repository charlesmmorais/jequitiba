//! Borda do `core` (F06b; seção 11; ADRs 0001, 0040, 0043 e 0044; critério C2, partes
//! mTLS e cabeçalho forjado). Servidor real em 127.0.0.1 com mTLS SPIFFE, PostgreSQL
//! 18.7 com as migrações reais e Valkey com TLS 1.3 híbrido e mTLS, em contêineres
//! descartáveis. Chaves, certificados, tokens e órgãos sintéticos.

mod comum;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use http_body_util::Full;
use hyper::body::Bytes;
use jequitiba_core::platform::api::edge::{
    AccessDenial, AccessDenialSink, DenialReason, EdgeLimits, EdgeState, router, serve,
};
use jequitiba_core::platform::domain::request_context::ActingVia;
use jequitiba_core::platform::infra::denylist::Denylist;
use jequitiba_core::platform::infra::https::{HttpResponse, Target, send};
use jequitiba_core::platform::infra::jwks::{FetchResult, JwksCache, JwksSource, JwksTiming};
use jequitiba_core::platform::infra::valkey::ValkeyClient;
use jequitiba_core::platform::port::pool_options;
use jequitiba_crypto::jwt::Validation;
use jequitiba_crypto::spiffe::SpiffeId;
use jequitiba_crypto::tls::{Acceptor, Connector, Identity, roots_from_pem_file};
use sqlx::postgres::{PgPool, PgPoolOptions};
use tokio::net::TcpListener;

const ORGAO_A: &str = "01940000-0000-7000-8000-00000000000a";
const ORGAO_B: &str = "01940000-0000-7000-8000-00000000000b";
const PESSOA: &str = "01940000-0000-7000-8000-0000000000a1";
const EMISSOR: &str = "https://localhost:8443/realms/jequitiba";
const VALKEY: &str =
    "valkey/valkey:9.2.2@sha256:1789cb9924bde095461d6d1f4543deefa5929aaff7808a86f4b8f0f275a60b91";

fn executa(prog: &str, args: &[&str], dir: &Path) -> Vec<u8> {
    let s = Command::new(prog)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("{prog} no PATH: {e}"));
    assert!(
        s.status.success(),
        "{prog} {args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
    s.stdout
}

fn b64url(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::new();
    for bloco in bytes.chunks(3) {
        let mut n = [0u8; 3];
        n[..bloco.len()].copy_from_slice(bloco);
        let v = (u32::from(n[0]) << 16) | (u32::from(n[1]) << 8) | u32::from(n[2]);
        for i in 0..=bloco.len() {
            s.push(char::from(T[((v >> (18 - 6 * i)) & 63) as usize]));
        }
    }
    s
}

fn hex_para_bytes(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).expect("hex"))
        .collect()
}

/// PKI e chaves do emissor, num diretório temporário.
struct Pki {
    dir: PathBuf,
}

impl Pki {
    fn new() -> Self {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("relógio")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("jequitiba-borda-{}-{n}", std::process::id()));
        std::fs::create_dir(&dir).expect("temporário novo");
        let p = Self { dir };
        p.o(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            "ca.key",
        ]);
        p.o(&[
            "req",
            "-x509",
            "-new",
            "-key",
            "ca.key",
            "-sha256",
            "-days",
            "1",
            "-subj",
            "/CN=CA de teste da borda",
            "-addext",
            "basicConstraints=critical,CA:TRUE,pathlen:0",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
            "-out",
            "ca.crt",
        ]);
        for (nome, spiffe) in [
            ("core", "core"),
            ("envoy", "envoy"),
            ("intruso", "intruso"),
            ("valkey", "valkey"),
        ] {
            p.cert(nome, spiffe);
        }
        p.o(&["genrsa", "-out", "emissor.key", "2048"]);
        p.o(&["genrsa", "-out", "outro-emissor.key", "2048"]);
        p
    }

    fn o(&self, args: &[&str]) -> Vec<u8> {
        executa("openssl", args, &self.dir)
    }

    fn cert(&self, nome: &str, spiffe: &str) {
        std::fs::write(
            self.dir.join(format!("{nome}.ext")),
            format!(
                "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n\
                 extendedKeyUsage=serverAuth,clientAuth\n\
                 subjectAltName=URI:spiffe://jequitiba.teste/{spiffe},DNS:localhost\n"
            ),
        )
        .expect("ext");
        let k0 = format!("{nome}.key0");
        let k = format!("{nome}.key");
        let csr = format!("{nome}.csr");
        let crt = format!("{nome}.crt");
        let ext = format!("{nome}.ext");
        self.o(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            &k0,
        ]);
        self.o(&["pkcs8", "-topk8", "-nocrypt", "-in", &k0, "-out", &k]);
        self.o(&[
            "req",
            "-new",
            "-key",
            &k,
            "-subj",
            &format!("/CN={nome}"),
            "-out",
            &csr,
        ]);
        self.o(&[
            "x509",
            "-req",
            "-in",
            &csr,
            "-CA",
            "ca.crt",
            "-CAkey",
            "ca.key",
            "-CAcreateserial",
            "-days",
            "1",
            "-sha256",
            "-extfile",
            &ext,
            "-out",
            &crt,
        ]);
        executa("chmod", &["0644", &k], &self.dir);
    }

    fn identidade(&self, nome: &str) -> Identity {
        Identity::from_pem_files(
            &self.dir.join(format!("{nome}.crt")),
            &self.dir.join(format!("{nome}.key")),
        )
        .expect("identidade")
    }

    fn conector(&self, cliente: Option<&str>, servidor: &str) -> Connector {
        Connector::new(
            cliente.map(|c| self.identidade(c)),
            roots_from_pem_file(&self.dir.join("ca.crt")).expect("CA"),
            SpiffeId::parse(&format!("spiffe://jequitiba.teste/{servidor}")).expect("spiffe"),
        )
        .expect("conector")
    }

    fn jwks(&self) -> String {
        let saida = String::from_utf8(self.o(&["rsa", "-in", "emissor.key", "-noout", "-modulus"]))
            .expect("utf-8");
        let n = hex_para_bytes(saida.trim().trim_start_matches("Modulus="));
        serde_json::json!({"keys": [
            {"kid": "k1", "kty": "RSA", "alg": "RS256", "use": "sig",
             "n": b64url(&n), "e": b64url(&[1, 0, 1])}
        ]})
        .to_string()
    }

    /// Token RS256 assinado pelo `openssl` com a chave dada.
    fn token(&self, chave: &str, claims: &serde_json::Value) -> String {
        let cab = serde_json::json!({"alg": "RS256", "typ": "JWT", "kid": "k1"});
        let entrada = format!(
            "{}.{}",
            b64url(cab.to_string().as_bytes()),
            b64url(claims.to_string().as_bytes())
        );
        std::fs::write(self.dir.join("entrada.txt"), &entrada).expect("entrada");
        let sig = self.o(&["dgst", "-sha256", "-sign", chave, "entrada.txt"]);
        format!("{entrada}.{}", b64url(&sig))
    }
}

impl Drop for Pki {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn agora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("relógio")
        .as_secs()
}

fn claims(tenant: &str, sid: &str) -> serde_json::Value {
    serde_json::json!({
        "iss": EMISSOR, "aud": ["account", "jequitiba-core"], "typ": "Bearer",
        "exp": agora() + 300, "iat": agora() - 5,
        "sub": PESSOA, "tenant_id": tenant, "sid": sid
    })
}

struct Fixo(String);

impl JwksSource for Fixo {
    fn fetch(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = FetchResult> + Send + '_>> {
        let j = self.0.clone();
        Box::pin(async move { Ok(j) })
    }
}

#[derive(Default)]
struct Registro(Mutex<Vec<AccessDenial>>);

impl AccessDenialSink for Registro {
    fn record(&self, d: AccessDenial) {
        self.0.lock().expect("registro").push(d);
    }
}

impl Registro {
    fn motivos(&self) -> Vec<DenialReason> {
        self.0
            .lock()
            .expect("registro")
            .iter()
            .map(|d| d.reason)
            .collect()
    }
    fn limpar(&self) {
        self.0.lock().expect("registro").clear();
    }
}

/// Valkey descartável com TLS 1.3, só `X25519MLKEM768` e mTLS.
struct ValkeyDescartavel {
    nome: String,
    porta: u16,
}

impl ValkeyDescartavel {
    fn subir(pki: &Pki) -> Self {
        let nome = format!("jequitiba-teste-valkey-{}-{}", std::process::id(), agora());
        let vol = format!("{}:/pki:ro", pki.dir.display());
        executa(
            "docker",
            &[
                "run",
                "-d",
                "--rm",
                "--name",
                &nome,
                "-p",
                "127.0.0.1::6379",
                "-v",
                &vol,
                VALKEY,
                "valkey-server",
                "--port",
                "0",
                "--tls-port",
                "6379",
                "--tls-cert-file",
                "/pki/valkey.crt",
                "--tls-key-file",
                "/pki/valkey.key",
                "--tls-ca-cert-file",
                "/pki/ca.crt",
                "--tls-protocols",
                "TLSv1.3",
                "--tls-groups",
                "X25519MLKEM768",
                "--tls-auth-clients",
                "yes",
                "--save",
                "",
                "--appendonly",
                "no",
            ],
            &pki.dir,
        );
        let mut v = Self { nome, porta: 0 };
        let m = String::from_utf8(executa("docker", &["port", &v.nome, "6379/tcp"], &pki.dir))
            .expect("utf-8");
        v.porta = m
            .lines()
            .find_map(|l| l.trim().rsplit(':').next()?.parse().ok())
            .expect("porta");
        v
    }
}

impl Drop for ValkeyDescartavel {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "-f", &self.nome])
            .output();
    }
}

async fn banco() -> (comum::PostgresDescartavel, PgPool, PgPool) {
    let pg = comum::PostgresDescartavel::subir();
    let porta = pg.porta;
    let url = |u: &str, s: &str| format!("postgres://{u}:{s}@127.0.0.1:{porta}/postgres");
    let admin = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url("postgres", "postgres"))
        .await
        .expect("administração");
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../db/migrations");
    let mut arquivos: Vec<_> = std::fs::read_dir(&raiz)
        .expect("db/migrations")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sql"))
        .collect();
    arquivos.sort();
    for arq in arquivos {
        let sql = std::fs::read_to_string(&arq).expect("migração");
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&admin)
            .await
            .unwrap_or_else(|e| panic!("{}: {e}", arq.display()));
    }
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "ALTER ROLE jequitiba_app PASSWORD 'senha-de-teste';
         INSERT INTO jequitiba.tenants (id, name) VALUES
           ('{ORGAO_A}', 'Órgão fictício A'), ('{ORGAO_B}', 'Órgão fictício B');
         INSERT INTO jequitiba.revoked_sessions (tenant_id, session_id, expires_at, reason) VALUES
           ('{ORGAO_A}', 'sessao-revogada', now() + interval '1 hour', 'teste');"
    )))
    .execute(&admin)
    .await
    .expect("cenário");
    let app = pool_options()
        .max_connections(2)
        .connect(&url("jequitiba_app", "senha-de-teste"))
        .await
        .expect("aplicação");
    (pg, admin, app)
}

/// Sobe a borda e devolve a porta.
async fn borda(pki: &Pki, denylist: Denylist, sink: Arc<Registro>) -> u16 {
    let estado = Arc::new(EdgeState {
        jwks: JwksCache::new(Arc::new(Fixo(pki.jwks())), JwksTiming::default()),
        validation: Validation {
            issuer: EMISSOR.into(),
            audience: "jequitiba-core".into(),
            leeway_secs: 30,
            token_type: "Bearer".into(),
        },
        denylist,
        sink: sink.clone(),
        acting_via: ActingVia::Ui,
    });
    let acceptor = Acceptor::new(
        pki.identidade("core"),
        roots_from_pem_file(&pki.dir.join("ca.crt")).expect("CA"),
        vec![SpiffeId::parse("spiffe://jequitiba.teste/envoy").expect("spiffe")],
    )
    .expect("acceptor");
    let l = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let porta = l.local_addr().expect("endereço").port();
    let limites = EdgeLimits {
        handshake_timeout: Duration::from_secs(1),
        ..EdgeLimits::default()
    };
    tokio::spawn(serve(l, acceptor, router(estado), sink, limites));
    porta
}

async fn pedir(
    con: &Connector,
    porta: u16,
    token: Option<&str>,
    extra: &[(&str, &str)],
) -> Result<HttpResponse, String> {
    let mut b = hyper::Request::builder()
        .method("GET")
        .uri("/v1/eu")
        .header("host", format!("localhost:{porta}"));
    if let Some(t) = token {
        b = b.header("authorization", format!("Bearer {t}"));
    }
    for (k, v) in extra {
        b = b.header(*k, *v);
    }
    send(
        con,
        &Target {
            host: "127.0.0.1",
            port: porta,
            server_name: "localhost",
        },
        b.body(Full::new(Bytes::new())).expect("pedido"),
        64 * 1024,
        Duration::from_secs(10),
    )
    .await
}

fn json(r: &HttpResponse) -> serde_json::Value {
    serde_json::from_slice(&r.body).expect("json")
}

// Um cenário só, com contêineres compartilhados: cada etapa depende do estado da anterior.
#[allow(clippy::too_many_lines)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn adr_0001_c2_borda_mtls_jwt_e_denylist() {
    let pki = Pki::new();
    let (_pg, _admin, app) = banco().await;
    let valkey = ValkeyDescartavel::subir(&pki);
    let cache = ValkeyClient::new(
        "127.0.0.1",
        valkey.porta,
        "localhost",
        pki.conector(Some("core"), "valkey"),
        Duration::from_secs(2),
    );
    // Espera o Valkey aceitar conexão (TLS 1.3 híbrido com mTLS).
    let inicio = Instant::now();
    while cache.get("jq:pronto").await.is_err() {
        assert!(
            inicio.elapsed() < Duration::from_secs(60),
            "Valkey não ficou pronto"
        );
        tokio::time::sleep(Duration::from_millis(300)).await;
    }

    let sink = Arc::new(Registro::default());
    let porta = borda(
        &pki,
        Denylist::new(app.clone(), Some(cache.clone())),
        sink.clone(),
    )
    .await;
    let envoy = pki.conector(Some("envoy"), "core");
    let bom = pki.token("emissor.key", &claims(ORGAO_A, "sessao-1"));

    // Caminho feliz: o contexto vem do token.
    let r = pedir(&envoy, porta, Some(&bom), &[]).await.expect("pedido");
    assert_eq!(r.status, 200, "{}", String::from_utf8_lossy(&r.body));
    assert_eq!(json(&r)["tenant_id"], ORGAO_A);
    assert_eq!(json(&r)["acting_via"], "Ui");

    // C2 · cabeçalho forjado: `x-tenant-id` (e os do Envoy) nunca mudam o órgão.
    let r = pedir(
        &envoy,
        porta,
        Some(&bom),
        &[
            ("x-tenant-id", ORGAO_B),
            (
                "x-forwarded-client-cert",
                "URI=spiffe://jequitiba.teste/intruso",
            ),
            ("x-jequitiba-tenant", ORGAO_B),
        ],
    )
    .await
    .expect("pedido");
    assert_eq!(r.status, 200);
    assert_eq!(
        json(&r)["tenant_id"],
        ORGAO_A,
        "o cabeçalho forjado mudou o órgão"
    );
    assert_eq!(sink.motivos(), []);

    // Sem token, token de outro emissor (chave e `iss`), token sem órgão: 401.
    let r = pedir(&envoy, porta, None, &[("x-tenant-id", ORGAO_A)])
        .await
        .expect("pedido");
    assert_eq!(r.status, 401);
    let outra_chave = pki.token("outro-emissor.key", &claims(ORGAO_A, "sessao-1"));
    assert_eq!(
        pedir(&envoy, porta, Some(&outra_chave), &[])
            .await
            .expect("p")
            .status,
        401
    );
    let mut c = claims(ORGAO_A, "sessao-1");
    c["iss"] = serde_json::json!("https://outro-keycloak.teste/realms/jequitiba");
    let outro_iss = pki.token("emissor.key", &c);
    assert_eq!(
        pedir(&envoy, porta, Some(&outro_iss), &[])
            .await
            .expect("p")
            .status,
        401
    );
    let mut c = claims(ORGAO_A, "sessao-1");
    c.as_object_mut().expect("obj").remove("tenant_id");
    let sem_orgao = pki.token("emissor.key", &c);
    assert_eq!(
        pedir(&envoy, porta, Some(&sem_orgao), &[])
            .await
            .expect("p")
            .status,
        401
    );
    assert_eq!(
        sink.motivos(),
        [
            DenialReason::MissingToken,
            DenialReason::InvalidToken,
            DenialReason::InvalidToken,
            DenialReason::Identity
        ]
    );
    // O registro não guarda o token.
    assert!(
        sink.0
            .lock()
            .expect("r")
            .iter()
            .all(|d| !d.detail.contains(&outra_chave[..40])),
        "token no registro"
    );
    sink.limpar();

    // Sessão revogada: a primeira consulta vai ao banco e grava `1` no cache; a segunda
    // é respondida pelo cache.
    let revogado = pki.token("emissor.key", &claims(ORGAO_A, "sessao-revogada"));
    for _ in 0..2 {
        assert_eq!(
            pedir(&envoy, porta, Some(&revogado), &[])
                .await
                .expect("p")
                .status,
            401
        );
    }
    let chave = format!("jq:sessao:{ORGAO_A}:sessao-revogada");
    assert_eq!(
        cache.get(&chave).await.expect("cache").as_deref(),
        Some(&b"1"[..])
    );
    // Revogação só no cache (o banco não tem): o cache é lido de fato.
    cache
        .set_ex(&format!("jq:sessao:{ORGAO_A}:sessao-so-no-cache"), b"1", 60)
        .await
        .expect("set");
    let so_cache = pki.token("emissor.key", &claims(ORGAO_A, "sessao-so-no-cache"));
    assert_eq!(
        pedir(&envoy, porta, Some(&so_cache), &[])
            .await
            .expect("p")
            .status,
        401
    );
    assert_eq!(sink.motivos(), [DenialReason::Revoked; 3]);
    sink.limpar();

    // Token revogado com o Valkey parado: vai ao PostgreSQL e recusa.
    drop(valkey);
    let parado = Arc::new(Registro::default());
    let cache_parado = ValkeyClient::new(
        "127.0.0.1",
        1,
        "localhost",
        pki.conector(Some("core"), "valkey"),
        Duration::from_millis(500),
    );
    let porta2 = borda(
        &pki,
        Denylist::new(app.clone(), Some(cache_parado)),
        parado.clone(),
    )
    .await;
    assert_eq!(
        pedir(&envoy, porta2, Some(&revogado), &[])
            .await
            .expect("p")
            .status,
        401
    );
    assert_eq!(parado.motivos(), [DenialReason::Revoked]);
    // E a sessão válida continua aceita pelo banco.
    assert_eq!(
        pedir(&envoy, porta2, Some(&bom), &[])
            .await
            .expect("p")
            .status,
        200
    );

    // Banco também fora: recusa com 503 (nunca aceita por falta de denylist).
    let morto = pool_options()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy("postgres://jequitiba_app:x@127.0.0.1:1/postgres")
        .expect("pool preguiçoso");
    let sem_banco = Arc::new(Registro::default());
    let porta3 = borda(&pki, Denylist::new(morto, None), sem_banco.clone()).await;
    assert_eq!(
        pedir(&envoy, porta3, Some(&bom), &[])
            .await
            .expect("p")
            .status,
        503
    );
    assert_eq!(sem_banco.motivos(), [DenialReason::DenylistUnavailable]);

    // C2 · mTLS: sem certificado cliente, e com identidade fora da lista, a conexão é
    // recusada no handshake e registrada.
    sink.limpar();
    let sem_cert = pki.conector(None, "core");
    assert!(pedir(&sem_cert, porta, Some(&bom), &[]).await.is_err());
    let intruso = pki.conector(Some("intruso"), "core");
    assert!(pedir(&intruso, porta, Some(&bom), &[]).await.is_err());
    // O registro do handshake é assíncrono no servidor.
    let inicio = Instant::now();
    while sink.motivos().len() < 2 && inicio.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(sink.motivos(), [DenialReason::Mtls, DenialReason::Mtls]);

    // Conexão TCP sem handshake (negação de serviço antes do mTLS): o servidor fecha no
    // prazo e registra.
    sink.limpar();
    let mut sem_handshake = tokio::net::TcpStream::connect(("127.0.0.1", porta))
        .await
        .expect("tcp");
    let mut buf = [0u8; 16];
    let lido = tokio::time::timeout(
        Duration::from_secs(5),
        tokio::io::AsyncReadExt::read(&mut sem_handshake, &mut buf),
    )
    .await
    .expect("o servidor não fechou a conexão parada no prazo");
    assert!(matches!(lido, Ok(0) | Err(_)), "{lido:?}");
    assert_eq!(sink.motivos(), [DenialReason::Mtls]);
    // A borda continua atendendo.
    assert_eq!(
        pedir(&envoy, porta, Some(&bom), &[])
            .await
            .expect("p")
            .status,
        200
    );
}
