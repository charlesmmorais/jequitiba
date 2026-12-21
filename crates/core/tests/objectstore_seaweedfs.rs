//! Porta `ObjectStore` contra o `SeaweedFS` 4.58 real (F08; seção 3.1 do plano do M0;
//! ADR 0024; ADR 0026, item 8). Contêiner descartável pelo CLI do Docker, gateway S3 com
//! TLS do próprio `SeaweedFS` e o cliente só com `X25519MLKEM768` (ADR 0044): se o
//! *handshake* híbrido não fechasse, nenhum caso passaria. Dados e credenciais sintéticos.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use jequitiba_core::platform::infra::object_store::contract::{self, ContractProbe};
use jequitiba_core::platform::port::s3::{META_HASH, META_HASH_ALG, S3Config, S3ObjectStore};
use jequitiba_core::platform::port::sigv4::Credentials;
use jequitiba_core::platform::port::{ObjectKey, ObjectStore, ObjectStoreError, UtcTime};
use jequitiba_crypto::spiffe::SpiffeId;
use jequitiba_crypto::tls::{Connector, roots_from_pem_file};

/// Imagem fixada por digest (V-56), a mesma do perfil `compose`.
const IMAGEM: &str = "chrislusf/seaweedfs:4.58@sha256:f26673b1a6c7545d8b68f70513ebe07b71d2c5d1173357039e5b679bcb5ea168";

const APP: (&str, &str) = ("app-teste", "segredo-sintetico-app");
const ADMIN: (&str, &str) = ("admin-teste", "segredo-sintetico-admin");
/// Credencial **com** `BypassGovernanceRetention`: prova que a recusa do CT-04 vem do
/// modo COMPLIANCE e não só da falta de permissão.
const BYPASS: (&str, &str) = ("bypass-teste", "segredo-sintetico-bypass");

/// Credencial da aplicação: Object Lock sem `BypassGovernanceRetention` e sem `Admin`.
const S3_JSON: &str = r#"{"identities":[
 {"name":"app-teste","credentials":[{"accessKey":"app-teste","secretKey":"segredo-sintetico-app"}],
  "actions":["Read","Write","List","Tagging","GetObjectRetention","PutObjectRetention",
             "GetObjectLegalHold","PutObjectLegalHold","GetBucketObjectLockConfiguration"]},
 {"name":"bypass-teste","credentials":[{"accessKey":"bypass-teste","secretKey":"segredo-sintetico-bypass"}],
  "actions":["Read","Write","List","GetObjectRetention","PutObjectRetention","GetObjectLegalHold",
             "PutObjectLegalHold","BypassGovernanceRetention"]},
 {"name":"admin-teste","credentials":[{"accessKey":"admin-teste","secretKey":"segredo-sintetico-admin"}],
  "actions":["Admin","Read","Write","List","Tagging"]}]}"#;

fn sufixo() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("relógio")
        .as_nanos();
    format!("{}-{n}", std::process::id())
}

fn executa(prog: &str, args: &[&str], dir: Option<&Path>) -> String {
    let mut c = Command::new(prog);
    c.args(args);
    if let Some(d) = dir {
        c.current_dir(d);
    }
    let s = c.output().unwrap_or_else(|e| panic!("{prog} no PATH: {e}"));
    assert!(
        s.status.success(),
        "{prog} {args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
    String::from_utf8_lossy(&s.stdout).trim().to_owned()
}

/// `SeaweedFS` descartável com gateway S3 em TLS; removido no `Drop`.
struct SeaweedDescartavel {
    nome: String,
    dir: PathBuf,
    porta: u16,
}

impl SeaweedDescartavel {
    fn subir() -> Self {
        let sfx = sufixo();
        let dir = std::env::temp_dir().join(format!("jequitiba-s3-{sfx}"));
        std::fs::create_dir(&dir).expect("temporário novo");
        let mut sw = Self {
            nome: format!("jequitiba-teste-s3-{sfx}"),
            dir,
            porta: 0,
        };
        sw.pki();
        std::fs::write(sw.dir.join("s3.json"), S3_JSON).expect("s3.json");
        let vol = format!("{}:/lab:ro", sw.dir.display());
        executa(
            "docker",
            &[
                "run",
                "-d",
                "--rm",
                "--name",
                &sw.nome,
                "-p",
                "127.0.0.1::8333",
                "-v",
                &vol,
                IMAGEM,
                "server",
                "-s3",
                "-s3.config=/lab/s3.json",
                "-s3.cert.file=/lab/s3.crt",
                "-s3.key.file=/lab/s3.key",
                "-master.telemetry=false",
                "-dir=/data",
            ],
            None,
        );
        let mapeada = executa("docker", &["port", &sw.nome, "8333/tcp"], None);
        sw.porta = mapeada
            .lines()
            .find_map(|l| l.rsplit(':').next()?.parse().ok())
            .expect("porta mapeada");
        sw
    }

    fn pki(&self) {
        let o = |args: &[&str]| {
            executa("openssl", args, Some(&self.dir));
        };
        o(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            "ca.key",
        ]);
        o(&[
            "req",
            "-x509",
            "-new",
            "-key",
            "ca.key",
            "-sha256",
            "-days",
            "1",
            "-subj",
            "/CN=CA de teste S3",
            "-addext",
            "basicConstraints=critical,CA:TRUE,pathlen:0",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
            "-out",
            "ca.crt",
        ]);
        std::fs::write(
            self.dir.join("s3.ext"),
            "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n\
             extendedKeyUsage=serverAuth\n\
             subjectAltName=URI:spiffe://jequitiba.teste/seaweedfs,DNS:localhost\n",
        )
        .expect("ext");
        o(&[
            "ecparam",
            "-name",
            "prime256v1",
            "-genkey",
            "-noout",
            "-out",
            "s3.key",
        ]);
        o(&[
            "req",
            "-new",
            "-key",
            "s3.key",
            "-subj",
            "/CN=seaweedfs",
            "-out",
            "s3.csr",
        ]);
        o(&[
            "x509",
            "-req",
            "-in",
            "s3.csr",
            "-CA",
            "ca.crt",
            "-CAkey",
            "ca.key",
            "-CAcreateserial",
            "-days",
            "1",
            "-sha256",
            "-extfile",
            "s3.ext",
            "-out",
            "s3.crt",
        ]);
        // O processo do contêiner precisa ler a chave do diretório montado (só leitura).
        executa("chmod", &["0644", "s3.key"], Some(&self.dir));
    }

    fn loja(&self, cred: (&str, &str), bucket: &str, spiffe: &str) -> S3ObjectStore {
        self.loja_com_nome(cred, bucket, spiffe, "localhost")
    }

    fn loja_com_nome(
        &self,
        cred: (&str, &str),
        bucket: &str,
        spiffe: &str,
        nome_dns: &str,
    ) -> S3ObjectStore {
        let roots = roots_from_pem_file(&self.dir.join("ca.crt")).expect("CA");
        let id = SpiffeId::parse(spiffe).expect("SPIFFE");
        let tls = Connector::new(None, roots, id).expect("cliente TLS");
        S3ObjectStore::new(
            S3Config {
                host: "127.0.0.1".into(),
                port: self.porta,
                server_name: nome_dns.into(),
                region: "us-east-1".into(),
                bucket: bucket.into(),
                credentials: Credentials {
                    access_key: cred.0.into(),
                    secret_key: cred.1.into(),
                },
                max_response_bytes: 1 << 20,
                timeout: Duration::from_secs(20),
            },
            tls,
        )
        .expect("adaptador")
    }

    /// Cria o bucket com Object Lock (credencial administrativa) e devolve a loja da
    /// aplicação. Espera o gateway ficar pronto.
    async fn bucket(&self, bucket: &str) -> S3ObjectStore {
        let admin = self.loja(ADMIN, bucket, SPIFFE_S3);
        let inicio = Instant::now();
        loop {
            match admin.create_bucket_with_object_lock().await {
                // 409: uma tentativa anterior criou o bucket, mas a resposta se perdeu.
                Ok(()) | Err(ObjectStoreError::Backend { status: 409, .. }) => break,
                Err(e) => {
                    assert!(
                        inicio.elapsed() < Duration::from_secs(120),
                        "SeaweedFS não ficou pronto: {e}"
                    );
                    tokio::time::sleep(Duration::from_millis(500)).await;
                }
            }
        }
        self.loja(APP, bucket, SPIFFE_S3)
    }
}

impl Drop for SeaweedDescartavel {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "-f", &self.nome])
            .output();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const SPIFFE_S3: &str = "spiffe://jequitiba.teste/seaweedfs";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn adr_0024_adr_0026_contrato_objectstore_seaweedfs_ct01_a_ct11() {
    let sw = SeaweedDescartavel::subir();
    let loja = sw.bucket("contrato").await;
    let resultados = contract::run_all(&loja, &format!("f08-{}", std::process::id())).await;
    let mut falhas = Vec::new();
    for (caso, r) in &resultados {
        match r {
            Ok(()) => eprintln!("{caso}: ok"),
            Err(e) => {
                eprintln!("{caso}: FALHOU: {e}");
                falhas.push(format!("{caso}: {e}"));
            }
        }
    }
    assert_eq!(resultados.len(), 10, "casos CT-01 a CT-09 e CT-11");
    assert!(falhas.is_empty(), "teste de contrato: {falhas:#?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn adr_0024_integridade_identidade_e_permissoes() {
    let sw = SeaweedDescartavel::subir();
    let loja = sw.bucket("integridade").await;

    // Conteúdo que não confere com o hash dos metadados é recusado na leitura (ADR 0042).
    let k = ObjectKey::new("adulterado/obj").unwrap();
    let corpo = b"conteudo sintetico".to_vec();
    let h = [
        (META_HASH_ALG.to_owned(), "sha-256".to_owned()),
        (META_HASH.to_owned(), "00".repeat(32)),
    ];
    let r = loja.request("PUT", Some(&k), &[], &h, corpo).await.unwrap();
    assert_eq!(r.status, 200);
    let v = r.header("x-amz-version-id").unwrap().to_owned();
    let v = jequitiba_core::platform::port::VersionId::new(&v).unwrap();
    assert!(matches!(
        loja.get(&k, &v).await,
        Err(ObjectStoreError::Integrity(_))
    ));

    // Algoritmo fora da lista fechada também (ADR 0044).
    let h = [
        (META_HASH_ALG.to_owned(), "md5".to_owned()),
        (META_HASH.to_owned(), "00".into()),
    ];
    let r = loja
        .request("PUT", Some(&k), &[], &h, b"x".to_vec())
        .await
        .unwrap();
    let v = jequitiba_core::platform::port::VersionId::new(r.header("x-amz-version-id").unwrap())
        .unwrap();
    assert!(matches!(
        loja.get(&k, &v).await,
        Err(ObjectStoreError::Integrity(_))
    ));

    // Servidor com identidade SPIFFE diferente da esperada: o cliente recusa (ADR 0040).
    let outra = sw.loja(APP, "integridade", "spiffe://jequitiba.teste/outro");
    assert!(matches!(
        outra.put(&k, b"y", None).await,
        Err(ObjectStoreError::Transport(_))
    ));

    // Nome DNS diferente do certificado: o cliente recusa (webpki).
    let outro_nome = sw.loja_com_nome(APP, "integridade", SPIFFE_S3, "outro.local");
    assert!(matches!(
        outro_nome.put(&k, b"y", None).await,
        Err(ObjectStoreError::Transport(_))
    ));

    // CT-04 reforçado: mesmo com `BypassGovernanceRetention`, o COMPLIANCE recusa.
    let travado = loja
        .put(&k, b"travado", Some(UtcTime::now().plus_secs(86_400)))
        .await
        .unwrap();
    let com_bypass = sw.loja(BYPASS, "integridade", SPIFFE_S3);
    assert!(matches!(
        com_bypass.delete_version(&k, &travado.version, true).await,
        Err(ObjectStoreError::Denied(_))
    ));
    assert!(loja.get(&k, &travado.version).await.is_ok());
    // Controle positivo: a mesma credencial apaga versão sem retenção (a recusa acima
    // não vem de falta da permissão de exclusão).
    let livre = loja.put(&k, b"livre", None).await.unwrap();
    com_bypass
        .delete_version(&k, &livre.version, false)
        .await
        .expect("credencial com bypass apaga versão sem retenção");

    // A credencial da aplicação não cria bucket nem usa bypass.
    let app_bucket = sw.loja(APP, "criado-pela-app", SPIFFE_S3);
    assert!(matches!(
        app_bucket.create_bucket_with_object_lock().await,
        Err(ObjectStoreError::Denied(_))
    ));

    // Segredo errado: a assinatura é recusada.
    let errada = sw.loja((APP.0, "segredo-errado"), "integridade", SPIFFE_S3);
    assert!(matches!(
        errada.put(&k, b"z", None).await,
        Err(ObjectStoreError::Denied(_))
    ));
    let _ = loja.list_versions(&k).await.unwrap();
}
