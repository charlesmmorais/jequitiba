//! Suíte de isolamento entre órgãos (RNF-01; ADR 0002; seção 11; critério C2, parte RLS).
//!
//! PostgreSQL 18.7 em contêiner descartável (`tests/comum`) com as migrações reais de `db/migrations/` e dois
//! órgãos sintéticos. A tabela de negócio fictícia fica num esquema só de teste, nunca
//! migrado em produção (suposição S-2), até as tabelas reais do M2.

mod comum;

use std::path::Path;

use jequitiba_core::platform::port::{
    ActingVia, PersonId, RequestContext, TenantId, TenantTx, begin, pool_options,
};
use sqlx::Row;
use sqlx::postgres::{PgPool, PgPoolOptions};

const ORGAO_A: &str = "01940000-0000-7000-8000-00000000000a";
const ORGAO_B: &str = "01940000-0000-7000-8000-00000000000b";
const PESSOA: &str = "01940000-0000-7000-8000-0000000000aa";

struct Banco {
    _pg: comum::PostgresDescartavel,
    /// Superusuário: só para preparar o cenário (ignora a RLS).
    admin: PgPool,
    /// Papel da aplicação (`jequitiba_app`): sem BYPASSRLS, sem posse.
    app: PgPool,
}

async fn banco() -> Banco {
    let pg = comum::PostgresDescartavel::subir();
    let porta = pg.porta;
    let url = |u: &str, s: &str| format!("postgres://{u}:{s}@127.0.0.1:{porta}/postgres");
    let admin = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url("postgres", "postgres"))
        .await
        .expect("conexão de administração");

    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../db/migrations");
    let mut arquivos: Vec<_> = std::fs::read_dir(&raiz)
        .expect("db/migrations")
        .map(|e| e.expect("entrada").path())
        .filter(|p| p.extension().is_some_and(|e| e == "sql"))
        .collect();
    arquivos.sort();
    assert_ne!(arquivos.len(), 0, "nenhuma migração");
    for arq in arquivos {
        let sql = std::fs::read_to_string(&arq).expect("leitura da migração");
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(&admin)
            .await
            .unwrap_or_else(|e| panic!("{}: {e}", arq.display()));
    }
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "ALTER ROLE jequitiba_app PASSWORD 'senha-de-teste';
         INSERT INTO jequitiba.tenants (id, name) VALUES
           ('{ORGAO_A}', 'Órgão fictício A'), ('{ORGAO_B}', 'Órgão fictício B');
         -- S-2: esquema só de teste, com tabela de negócio fictícia na política padrão.
         CREATE SCHEMA teste_isolamento AUTHORIZATION jequitiba_owner;
         SET ROLE jequitiba_owner;
         CREATE TABLE teste_isolamento.caso_ficticio (
           id uuid PRIMARY KEY DEFAULT uuidv7(),
           tenant_id uuid NOT NULL REFERENCES jequitiba.tenants (id),
           titulo text NOT NULL);
         ALTER TABLE teste_isolamento.caso_ficticio ENABLE ROW LEVEL SECURITY;
         ALTER TABLE teste_isolamento.caso_ficticio FORCE ROW LEVEL SECURITY;
         CREATE POLICY tenant_isolation ON teste_isolamento.caso_ficticio
           USING (tenant_id = current_setting('app.tenant_id')::uuid)
           WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);
         GRANT USAGE ON SCHEMA teste_isolamento TO jequitiba_app;
         GRANT SELECT, INSERT, UPDATE, DELETE ON teste_isolamento.caso_ficticio TO jequitiba_app;
         RESET ROLE;
         INSERT INTO teste_isolamento.caso_ficticio (tenant_id, titulo) VALUES
           ('{ORGAO_A}', 'caso de A'), ('{ORGAO_B}', 'caso de B');
         INSERT INTO jequitiba.revoked_sessions (tenant_id, session_id, expires_at, reason) VALUES
           ('{ORGAO_A}', 'sessao-a', now() + interval '1 hour', 'teste'),
           ('{ORGAO_B}', 'sessao-b', now() + interval '1 hour', 'teste');
         INSERT INTO jequitiba.cohort_keys (tenant_id, kind, cohort, vault_key_name, key_alg) VALUES
           ('{ORGAO_A}', 'annual', '2026', 'transit/a/2026', 'aes-256-gcm'),
           ('{ORGAO_B}', 'annual', '2026', 'transit/b/2026', 'aes-256-gcm');"
    )))
    .execute(&admin)
    .await
    .expect("cenário sintético");
    let app = pool_options()
        .max_connections(1)
        .connect(&url("jequitiba_app", "senha-de-teste"))
        .await
        .expect("conexão do papel da aplicação");
    Banco {
        _pg: pg,
        admin,
        app,
    }
}

fn ctx(tenant: &str) -> RequestContext {
    let t: TenantId = tenant.parse().expect("tenant");
    let p: PersonId = PESSOA.parse().expect("pessoa");
    RequestContext::new(t, p, ActingVia::Api, "sessao-de-teste", None).expect("contexto")
}

async fn contar(tx: &mut TenantTx, sql: &str) -> i64 {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(tx.conn())
        .await
        .expect("consulta")
        .get::<i64, _>(0)
}

async fn executar(tx: &mut TenantTx, sql: &str) -> Result<u64, sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(sql.to_owned()))
        .execute(tx.conn())
        .await
        .map(|r| r.rows_affected())
}

#[tokio::test]
async fn rnf_01_cada_orgao_le_so_as_proprias_linhas() {
    let b = banco().await;
    for (orgao, outro) in [(ORGAO_A, ORGAO_B), (ORGAO_B, ORGAO_A)] {
        let mut tx = begin(&b.app, &ctx(orgao)).await.expect("transação");
        for tabela in [
            "jequitiba.tenants",
            "jequitiba.revoked_sessions",
            "jequitiba.cohort_keys",
            "teste_isolamento.caso_ficticio",
        ] {
            let n = contar(&mut tx, &format!("SELECT count(*) FROM {tabela}")).await;
            assert_eq!(n, 1, "{tabela} em {orgao}");
        }
        let alheio = contar(
            &mut tx,
            &format!(
                "SELECT count(*) FROM teste_isolamento.caso_ficticio WHERE tenant_id = '{outro}'"
            ),
        )
        .await;
        assert_eq!(alheio, 0, "linha de outro órgão visível para {orgao}");
        tx.rollback().await.expect("rollback");
    }
}

#[tokio::test]
async fn rnf_01_escrita_em_outro_orgao_e_recusada() {
    let b = banco().await;
    for sql in [
        format!(
            "INSERT INTO teste_isolamento.caso_ficticio (tenant_id, titulo) VALUES ('{ORGAO_B}', 'invasão')"
        ),
        format!(
            "INSERT INTO jequitiba.revoked_sessions (tenant_id, session_id, expires_at, reason) \
             VALUES ('{ORGAO_B}', 'x', now(), 'invasão')"
        ),
        format!(
            "INSERT INTO jequitiba.cohort_keys (tenant_id, kind, cohort, vault_key_name, key_alg) \
             VALUES ('{ORGAO_B}', 'annual', '2027', 'x', 'aes-256-gcm')"
        ),
        format!("UPDATE teste_isolamento.caso_ficticio SET tenant_id = '{ORGAO_B}'"),
    ] {
        let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
        let erro = executar(&mut tx, &sql).await.expect_err(&sql);
        let codigo = erro
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::code)
            .map(|c| c.to_string());
        assert_eq!(codigo.as_deref(), Some("42501"), "{sql}: {erro}");
        tx.rollback().await.expect("rollback");
    }
}

#[tokio::test]
async fn rnf_01_update_e_delete_cruzados_nao_afetam_outro_orgao() {
    let b = banco().await;
    let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
    for sql in [
        format!(
            "UPDATE teste_isolamento.caso_ficticio SET titulo = 'alterado' WHERE tenant_id = '{ORGAO_B}'"
        ),
        format!("DELETE FROM teste_isolamento.caso_ficticio WHERE tenant_id = '{ORGAO_B}'"),
    ] {
        assert_eq!(executar(&mut tx, &sql).await.expect(&sql), 0, "{sql}");
    }
    tx.commit().await.expect("commit");
    let titulo: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT titulo FROM teste_isolamento.caso_ficticio WHERE tenant_id = '{ORGAO_B}'"
    )))
    .fetch_one(&b.admin)
    .await
    .expect("linha de B intacta");
    assert_eq!(titulo, "caso de B");
}

#[tokio::test]
async fn rnf_01_sem_contexto_a_consulta_falha_fechada() {
    let b = banco().await;
    // Conexão nova: o parâmetro nem existe.
    let erro = sqlx::query("SELECT count(*) FROM teste_isolamento.caso_ficticio")
        .fetch_one(&b.app)
        .await
        .expect_err("sem contexto não pode ler");
    assert!(erro.to_string().contains("app.tenant_id"), "{erro}");
    // Mesma conexão depois de uma transação com contexto (pool de 1 conexão): o
    // set_config era local à transação e não vaza para a seguinte.
    let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
    assert_eq!(
        contar(
            &mut tx,
            "SELECT count(*) FROM teste_isolamento.caso_ficticio"
        )
        .await,
        1
    );
    tx.commit().await.expect("commit");
    let erro = sqlx::query("SELECT count(*) FROM teste_isolamento.caso_ficticio")
        .fetch_one(&b.app)
        .await
        .expect_err("o contexto não pode vazar entre transações");
    let texto = erro.to_string();
    assert!(
        texto.contains("uuid") || texto.contains("app.tenant_id"),
        "{texto}"
    );
}

#[tokio::test]
async fn rnf_01_papel_da_aplicacao_nao_contorna_a_rls() {
    let b = banco().await;
    // 42501: privilégio insuficiente (inclui "must be owner"); 42704: objeto inexistente
    // para o papel. Erro de sintaxe (42601) não conta como recusa.
    for (sql, esperado) in [
        ("SET ROLE jequitiba_owner", "42501"),
        (
            "ALTER TABLE teste_isolamento.caso_ficticio DISABLE ROW LEVEL SECURITY",
            "42501",
        ),
        (
            "ALTER TABLE teste_isolamento.caso_ficticio NO FORCE ROW LEVEL SECURITY",
            "42501",
        ),
        (
            "DROP POLICY tenant_isolation ON teste_isolamento.caso_ficticio",
            "42501",
        ),
        ("ALTER ROLE jequitiba_app BYPASSRLS", "42501"),
        (
            "UPDATE jequitiba.revoked_sessions SET reason = 'x'",
            "42501",
        ),
        ("DELETE FROM jequitiba.revoked_sessions", "42501"),
        ("DELETE FROM jequitiba.cohort_keys", "42501"),
        ("TRUNCATE jequitiba.revoked_sessions", "42501"),
        ("TRUNCATE teste_isolamento.caso_ficticio", "42501"),
        (
            "INSERT INTO jequitiba.tenants (name) VALUES ('órgão novo')",
            "42501",
        ),
        ("CREATE TABLE jequitiba.invasora (x int)", "42501"),
    ] {
        let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
        let erro = executar(&mut tx, sql).await.expect_err(sql);
        let codigo = erro
            .as_database_error()
            .and_then(sqlx::error::DatabaseError::code)
            .map(|c| c.to_string());
        assert_eq!(codigo.as_deref(), Some(esperado), "{sql}: {erro}");
        tx.rollback().await.expect("rollback");
    }
    // row_security = off não desliga a política para quem não tem BYPASSRLS: dá erro.
    let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
    executar(&mut tx, "SET LOCAL row_security = off")
        .await
        .expect("set");
    assert!(
        sqlx::query("SELECT count(*) FROM teste_isolamento.caso_ficticio")
            .fetch_one(tx.conn())
            .await
            .is_err(),
        "row_security = off não pode liberar as linhas"
    );
    tx.rollback().await.expect("rollback");
}

#[tokio::test]
async fn rnf_01_contexto_de_sessao_nao_passa_para_a_proxima_requisicao() {
    let b = banco().await;
    // Um repositório indevido fixa o contexto de B para a sessão inteira (false).
    let mut tx = begin(&b.app, &ctx(ORGAO_A)).await.expect("transação");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT set_config('app.tenant_id', '{ORGAO_B}', false)"
    )))
    .execute(tx.conn())
    .await
    .expect("set_config de sessão");
    tx.commit().await.expect("commit");
    // O pool (1 conexão) descarta a conexão contaminada: a próxima consulta sem contexto
    // falha fechada em vez de ler as linhas de B.
    let erro = sqlx::query("SELECT count(*) FROM teste_isolamento.caso_ficticio")
        .fetch_one(&b.app)
        .await
        .expect_err("contexto de sessão vazou para a requisição seguinte");
    assert!(erro.to_string().contains("app.tenant_id"), "{erro}");
}
