//! PostgreSQL descartável para testes de integração, pelo CLI do Docker e só com a
//! biblioteca padrão. Substitui o `testcontainers`, cuja árvore trazia crate sem
//! manutenção (RUSTSEC-2026-0543, `chrono`; regra 3 da seção 15).

use std::process::Command;
use std::time::{Duration, Instant};

/// Imagem fixada por digest (V-72).
pub const IMAGEM: &str =
    "postgres:18.7@sha256:5bf055c7e002b432aea71501b03b09c53097f68e4456a87529efb48637fae579";

/// Contêiner PostgreSQL; removido no `Drop`.
pub struct PostgresDescartavel {
    nome: String,
    /// Porta no host (127.0.0.1).
    pub porta: u16,
}

fn docker(args: &[&str]) -> String {
    let saida = Command::new("docker")
        .args(args)
        .output()
        .expect("docker no PATH (Docker é obrigatório nos testes de integração)");
    assert!(
        saida.status.success(),
        "docker {args:?}: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    String::from_utf8_lossy(&saida.stdout).trim().to_owned()
}

impl PostgresDescartavel {
    /// Sobe o contêiner e espera o banco aceitar conexão.
    #[must_use]
    pub fn subir() -> Self {
        let sufixo = format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("relógio")
                .as_nanos()
        );
        let nome = format!("jequitiba-teste-pg-{sufixo}");
        docker(&[
            "run",
            "-d",
            "--rm",
            "--name",
            &nome,
            "-e",
            "POSTGRES_PASSWORD=postgres",
            "-p",
            "127.0.0.1::5432",
            IMAGEM,
        ]);
        // Guarda criada antes de qualquer outra coisa: o Drop remove o contêiner mesmo se
        // algo abaixo falhar.
        let mut pg = Self { nome, porta: 0 };
        let mapeada = docker(&["port", &pg.nome, "5432/tcp"]);
        let porta = mapeada
            .lines()
            .find_map(|l| l.rsplit(':').next()?.parse().ok())
            .expect("porta mapeada");
        pg.porta = porta;
        let inicio = Instant::now();
        loop {
            let pronto = Command::new("docker")
                .args([
                    "exec",
                    &pg.nome,
                    "psql",
                    "-U",
                    "postgres",
                    "-h",
                    "127.0.0.1",
                    "-c",
                    "SELECT 1",
                ])
                .output()
                .is_ok_and(|s| s.status.success());
            if pronto {
                return pg;
            }
            assert!(
                inicio.elapsed() < Duration::from_secs(120),
                "PostgreSQL não ficou pronto"
            );
            std::thread::sleep(Duration::from_millis(300));
        }
    }
}

impl Drop for PostgresDescartavel {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "-f", &self.nome])
            .output();
    }
}
