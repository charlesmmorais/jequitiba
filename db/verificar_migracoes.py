#!/usr/bin/env python3
"""Verificador de migrações do Jequitibá (F05 do M0; seção 11; critério C3).

Aplica todas as migrações de `db/migrations/` em ordem, num PostgreSQL 18.7 descartável
(Docker), e confere o **catálogo** do banco resultante, não o texto do SQL:

- toda tabela fica no esquema `jequitiba`, tem dono `jequitiba_owner`, não é `UNLOGGED`
  (salvo lista própria, vazia no M0) e tem RLS ligada **e** `FORCE`;
- toda política permissiva, de qualquer comando, tem a forma canônica **exata**
  (`tenant_id = current_setting('app.tenant_id')::uuid`, ou `id = …` nas tabelas de
  plataforma com comentário `plataforma: <motivo>`), em USING e, quando o comando
  escreve, também em WITH CHECK explícito; comparação da expressão inteira, nunca por
  trecho (`… OR true` reprova);
- existe a política padrão (`FOR ALL`) com USING e WITH CHECK canônicos;
- tabela sem `tenant_id` só com comentário `plataforma: <motivo>`;
- toda view tem `security_invoker = true`;
- função `SECURITY DEFINER` só se estiver em `db/security_definer_allowlist.txt`;
- o papel da aplicação (`jequitiba_app`) não é superusuário, não tem `BYPASSRLS`,
  `CREATEROLE` nem `CREATEDB`, não participa de outro papel, não é dono de nada, não pode
  criar objeto em esquema nem no banco e não tem `TRUNCATE` (que ignora a RLS),
  `TRIGGER` nem `REFERENCES` em tabela alguma.

Uso: python db/verificar_migracoes.py [--migracoes <pasta>] [--allowlist <arquivo>]
Saída 0 se aprovado; 1 com os apontamentos; 2 se o Docker ou o banco não estiver disponível.
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
import uuid
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[1]
# Mesmo digest da suíte Rust (V-72).
IMAGEM = "postgres:18.7@sha256:5bf055c7e002b432aea71501b03b09c53097f68e4456a87529efb48637fae579"
ESQUEMAS_PERMITIDOS = {"jequitiba"}
DONO = "jequitiba_owner"
# Tabelas UNLOGGED permitidas (seção 11: só a busca do M2–M5). Vazia no M0.
UNLOGGED_PERMITIDAS: set[str] = set()
APP_ROLE = "jequitiba_app"


class Indisponivel(Exception):
    """Docker ou banco indisponível: não é reprovação das migrações."""


def _docker(*args: str, entrada: str | None = None, timeout: int = 120) -> subprocess.CompletedProcess:
    try:
        return subprocess.run(["docker", *args], input=entrada, capture_output=True, text=True,
                              encoding="utf-8", errors="replace", timeout=timeout)
    except FileNotFoundError as e:
        raise Indisponivel("docker não encontrado") from e


class Banco:
    """Um contêiner PostgreSQL descartável; cada verificação usa um banco novo nele."""

    def __init__(self) -> None:
        self.nome = f"jequitiba-verificador-{uuid.uuid4().hex[:10]}"
        r = _docker("run", "-d", "--rm", "--name", self.nome, "-e", "POSTGRES_PASSWORD=verificador",
                    "-e", "POSTGRES_HOST_AUTH_METHOD=trust", IMAGEM, timeout=600)
        if r.returncode != 0:
            raise Indisponivel(f"não foi possível subir {IMAGEM}: {r.stderr.strip()}")
        for _ in range(120):
            if _docker("exec", self.nome, "pg_isready", "-U", "postgres", "-h", "127.0.0.1").returncode == 0:
                # pg_isready responde antes do fim do initdb na primeira subida; confirma.
                if self.psql("postgres", "SELECT 1").returncode == 0:
                    return
            time.sleep(0.5)
        self.fechar()
        raise Indisponivel("PostgreSQL não ficou pronto")

    def psql(self, banco: str, sql: str, *extra: str) -> subprocess.CompletedProcess:
        return _docker("exec", "-i", self.nome, "psql", "-h", "127.0.0.1", "-U", "postgres", "-d", banco,
                       "-v", "ON_ERROR_STOP=1", "-X", "-q", *extra, entrada=sql)

    def fechar(self) -> None:
        _docker("rm", "-f", self.nome)

    def __enter__(self) -> "Banco":
        return self

    def __exit__(self, *_: object) -> None:
        self.fechar()


CATALOGO = r"""
WITH esquemas AS (
  SELECT oid, nspname FROM pg_namespace
  WHERE nspname NOT IN ('pg_catalog', 'information_schema', 'pg_toast')
    AND nspname NOT LIKE 'pg_temp%' AND nspname NOT LIKE 'pg_toast_temp%'
),
app AS (SELECT oid FROM pg_roles WHERE rolname = 'jequitiba_app'),
tabelas AS (
  SELECT c.oid, n.nspname AS esquema, n.nspname || '.' || c.relname AS nome,
         c.relrowsecurity AS rls, c.relforcerowsecurity AS force, c.relpersistence AS persistencia,
         pg_get_userbyid(c.relowner) AS dono,
         EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'
                 AND NOT a.attisdropped) AS tem_tenant,
         obj_description(c.oid, 'pg_class') AS comentario
  FROM pg_class c JOIN esquemas n ON n.oid = c.relnamespace
  WHERE c.relkind IN ('r', 'p')
)
SELECT json_build_object(
  'tabelas', (SELECT coalesce(json_agg(json_build_object(
      'nome', t.nome, 'esquema', t.esquema, 'rls', t.rls, 'force', t.force,
      'persistencia', t.persistencia, 'dono', t.dono, 'tem_tenant', t.tem_tenant,
      'comentario', t.comentario,
      'politicas', (SELECT coalesce(json_agg(json_build_object(
          'nome', p.polname, 'comando', p.polcmd::text, 'permissiva', p.polpermissive,
          'using', pg_get_expr(p.polqual, p.polrelid), 'check', pg_get_expr(p.polwithcheck, p.polrelid)
        ) ORDER BY p.polname), '[]') FROM pg_policy p WHERE p.polrelid = t.oid),
      'privilegios_app', (SELECT coalesce(json_agg(DISTINCT x.privilege_type ORDER BY x.privilege_type), '[]')
        FROM pg_class c, aclexplode(coalesce(c.relacl, acldefault('r', c.relowner))) x, app
        WHERE c.oid = t.oid AND x.grantee = app.oid)
    ) ORDER BY t.nome), '[]') FROM tabelas t),
  'outras_relacoes', (SELECT coalesce(json_agg(json_build_object(
      'nome', n.nspname || '.' || c.relname, 'tipo', c.relkind::text, 'dono', pg_get_userbyid(c.relowner),
      'esquema', n.nspname) ORDER BY 1), '[]')
    FROM pg_class c JOIN esquemas n ON n.oid = c.relnamespace WHERE c.relkind IN ('v', 'm', 'S', 'f')),
  'views', (SELECT coalesce(json_agg(json_build_object(
      'nome', n.nspname || '.' || c.relname, 'opcoes', c.reloptions) ORDER BY c.relname), '[]')
    FROM pg_class c JOIN esquemas n ON n.oid = c.relnamespace WHERE c.relkind IN ('v', 'm')),
  'definer', (SELECT coalesce(json_agg(p.oid::regprocedure::text ORDER BY 1), '[]')
    FROM pg_proc p JOIN esquemas n ON n.oid = p.pronamespace WHERE p.prosecdef),
  'app', (SELECT json_build_object('super', r.rolsuper, 'bypassrls', r.rolbypassrls,
      'createrole', r.rolcreaterole, 'createdb', r.rolcreatedb,
      'membro_de', (SELECT coalesce(json_agg(pg_get_userbyid(m.roleid) ORDER BY 1), '[]')
                    FROM pg_auth_members m WHERE m.member = r.oid),
      'dono_de', (SELECT coalesce(jsonb_agg(n.nspname || '.' || c.relname ORDER BY 1), '[]'::jsonb)
                  FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relowner = r.oid)
                 || (SELECT coalesce(jsonb_agg(n.nspname ORDER BY 1), '[]'::jsonb)
                     FROM pg_namespace n WHERE n.nspowner = r.oid)
                 || (SELECT coalesce(jsonb_agg(p.oid::regprocedure::text ORDER BY 1), '[]'::jsonb)
                     FROM pg_proc p WHERE p.proowner = r.oid),
      'cria_em_esquema', (SELECT coalesce(json_agg(n.nspname ORDER BY 1), '[]') FROM esquemas n
                          WHERE has_schema_privilege(r.oid, n.oid, 'CREATE')),
      'cria_no_banco', has_database_privilege(r.oid, current_database(), 'CREATE'))
    FROM pg_roles r WHERE r.rolname = 'jequitiba_app')
);
"""

PRIVILEGIOS_PROIBIDOS_APP = {"TRUNCATE", "TRIGGER", "REFERENCES"}


def canonica(coluna: str) -> str:
    """Forma exata que o PostgreSQL 18 devolve para a política padrão."""
    return f"({coluna} = (current_setting('app.tenant_id'::text))::uuid)"


def _igual(expr: str | None, coluna: str) -> bool:
    return expr is not None and " ".join(expr.split()) == canonica(coluna)


def analisar(cat: dict, allowlist: set[str]) -> list[str]:
    erros: list[str] = []
    for t in cat["tabelas"]:
        nome = t["nome"]
        if t["esquema"] not in ESQUEMAS_PERMITIDOS:
            erros.append(f"{nome}: esquema fora de {sorted(ESQUEMAS_PERMITIDOS)}")
        if t["dono"] != DONO:
            erros.append(f"{nome}: dono {t['dono']}, esperado {DONO}")
        if t["persistencia"] == "u" and nome not in UNLOGGED_PERMITIDAS:
            erros.append(f"{nome}: UNLOGGED fora da lista permitida (vazia no M0)")
        if not t["rls"]:
            erros.append(f"{nome}: RLS desligada (ENABLE ROW LEVEL SECURITY)")
        if not t["force"]:
            erros.append(f"{nome}: falta FORCE ROW LEVEL SECURITY")
        for priv in sorted(set(t["privilegios_app"]) & PRIVILEGIOS_PROIBIDOS_APP):
            erros.append(f"{nome}: {APP_ROLE} tem {priv} (TRUNCATE ignora a RLS; TRIGGER e REFERENCES não são da aplicação)")
        coluna = "tenant_id"
        if not t["tem_tenant"]:
            comentario = (t["comentario"] or "").strip()
            if not comentario.lower().startswith("plataforma:"):
                erros.append(f"{nome}: tabela sem tenant_id e sem comentário 'plataforma: <motivo>'")
                continue
            coluna = "id"
        pols = t["politicas"]
        if not pols:
            erros.append(f"{nome}: tabela sem política de linha")
            continue
        if not any(p["permissiva"] and p["comando"] == "*" and _igual(p["using"], coluna)
                   and _igual(p["check"], coluna) for p in pols):
            erros.append(f"{nome}: falta a política padrão (FOR ALL) com USING e WITH CHECK canônicos explícitos")
        for p in pols:
            if not p["permissiva"]:
                continue  # restritiva só restringe
            rotulo = f"{nome}: política {p['nome']}"
            if p["using"] is not None and not _igual(p["using"], coluna):
                erros.append(f"{rotulo}: USING fora da forma canônica ({p['using']})")
            if p["comando"] in {"*", "a", "w"}:
                if p["check"] is None and p["comando"] != "*":
                    erros.append(f"{rotulo}: escrita sem WITH CHECK explícito")
                elif p["check"] is not None and not _igual(p["check"], coluna):
                    erros.append(f"{rotulo}: WITH CHECK permissivo ou fora da forma canônica ({p['check']})")
    for r in cat["outras_relacoes"]:
        if r["esquema"] not in ESQUEMAS_PERMITIDOS:
            erros.append(f"{r['nome']}: esquema fora de {sorted(ESQUEMAS_PERMITIDOS)}")
        if r["dono"] != DONO:
            erros.append(f"{r['nome']}: dono {r['dono']}, esperado {DONO}")
    for v in cat["views"]:
        if "security_invoker=true" not in (v["opcoes"] or []):
            erros.append(f"{v['nome']}: view sem security_invoker = true")
    for f in cat["definer"]:
        if f not in allowlist:
            erros.append(f"{f}: SECURITY DEFINER fora de db/security_definer_allowlist.txt")
    app = cat.get("app")
    if not app:
        erros.append(f"papel {APP_ROLE} ausente")
    else:
        for chave, texto in [("super", "é superusuário"), ("bypassrls", "tem BYPASSRLS"),
                             ("createrole", "tem CREATEROLE"), ("createdb", "tem CREATEDB")]:
            if app[chave]:
                erros.append(f"papel {APP_ROLE} {texto}")
        for papel in app["membro_de"]:
            erros.append(f"papel {APP_ROLE} participa de {papel} (SET ROLE contornaria a posse)")
        for obj in app["dono_de"]:
            erros.append(f"papel {APP_ROLE} é dono de {obj}")
        for esq in app["cria_em_esquema"]:
            erros.append(f"papel {APP_ROLE} pode criar objetos no esquema {esq}")
        if app["cria_no_banco"]:
            erros.append(f"papel {APP_ROLE} pode criar esquemas no banco")
    return erros


def ler_allowlist(arq: Path) -> set[str]:
    if not arq.exists():
        return set()
    linhas = (l.split("#", 1)[0].strip() for l in arq.read_text(encoding="utf-8").splitlines())
    return {l for l in linhas if l}


def verificar(banco: Banco, migracoes: Path, allowlist: set[str]) -> list[str]:
    """Cria um banco novo no contêiner, aplica as migrações e devolve os apontamentos."""
    nome = f"v_{uuid.uuid4().hex[:12]}"
    r = banco.psql("postgres", f'CREATE DATABASE "{nome}";')
    if r.returncode != 0:
        raise Indisponivel(r.stderr.strip())
    try:
        arquivos = sorted(migracoes.glob("*.sql"))
        if not arquivos:
            return [f"nenhuma migração em {migracoes}"]
        for arq in arquivos:
            r = banco.psql(nome, arq.read_text(encoding="utf-8"), "--single-transaction")
            if r.returncode != 0:
                return [f"{arq.name}: falhou ao aplicar: {r.stderr.strip()}"]
        r = banco.psql(nome, CATALOGO, "-At")
        if r.returncode != 0:
            raise Indisponivel(f"consulta ao catálogo falhou: {r.stderr.strip()}")
        return analisar(json.loads(r.stdout), allowlist)
    finally:
        banco.psql("postgres", f'DROP DATABASE IF EXISTS "{nome}" WITH (FORCE);')


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--migracoes", type=Path, default=RAIZ / "db" / "migrations")
    ap.add_argument("--allowlist", type=Path, default=RAIZ / "db" / "security_definer_allowlist.txt")
    args = ap.parse_args(argv)
    try:
        with Banco() as banco:
            erros = verificar(banco, args.migracoes, ler_allowlist(args.allowlist))
    except Indisponivel as e:
        print(f"ERRO: verificador indisponível: {e}", file=sys.stderr)
        return 2
    if erros:
        print("REPROVADO")
        for e in erros:
            print(" -", e)
        return 1
    n = len(list(args.migracoes.glob("*.sql")))
    print(f"APROVADO: {n} migrações aplicadas em {IMAGEM}; catálogo conferido")
    return 0


if __name__ == "__main__":
    sys.exit(main())
