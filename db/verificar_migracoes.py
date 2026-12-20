#!/usr/bin/env python3
"""Verificador de migrações do Jequitibá (F05 do M0; seção 11; critério C3).

Aplica todas as migrações de `db/migrations/` em ordem, num PostgreSQL 18.7 descartável
(Docker), e confere o **catálogo** do banco resultante, não o texto do SQL:

- toda tabela fora dos esquemas do sistema tem RLS ligada **e** `FORCE`;
- tabela com coluna `tenant_id` tem política, e toda política que permite escrita tem
  `WITH CHECK` presa a `current_setting('app.tenant_id')` (nada de `true`, nem de outro
  tenant);
- tabela sem `tenant_id` só é aceita com comentário `plataforma: <motivo>` e com
  política presa a `app.tenant_id`;
- política permissiva com `USING (true)` é recusada;
- toda view tem `security_invoker = true`;
- função `SECURITY DEFINER` só se estiver em `db/security_definer_allowlist.txt`;
- o papel da aplicação (`jequitiba_app`) não é superusuário, não tem `BYPASSRLS` e não é
  dono de nenhuma relação nem esquema.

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
IMAGEM = "postgres:18.7"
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
tabelas AS (
  SELECT c.oid, n.nspname || '.' || c.relname AS nome, c.relrowsecurity AS rls,
         c.relforcerowsecurity AS force,
         EXISTS (SELECT 1 FROM pg_attribute a WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'
                 AND NOT a.attisdropped) AS tem_tenant,
         obj_description(c.oid, 'pg_class') AS comentario
  FROM pg_class c JOIN esquemas n ON n.oid = c.relnamespace
  WHERE c.relkind IN ('r', 'p')
)
SELECT json_build_object(
  'tabelas', (SELECT coalesce(json_agg(json_build_object(
      'nome', t.nome, 'rls', t.rls, 'force', t.force, 'tem_tenant', t.tem_tenant,
      'comentario', t.comentario,
      'politicas', (SELECT coalesce(json_agg(json_build_object(
          'nome', p.polname, 'comando', p.polcmd::text, 'permissiva', p.polpermissive,
          'using', pg_get_expr(p.polqual, p.polrelid), 'check', pg_get_expr(p.polwithcheck, p.polrelid)
        ) ORDER BY p.polname), '[]') FROM pg_policy p WHERE p.polrelid = t.oid)
    ) ORDER BY t.nome), '[]') FROM tabelas t),
  'views', (SELECT coalesce(json_agg(json_build_object(
      'nome', n.nspname || '.' || c.relname, 'opcoes', c.reloptions) ORDER BY c.relname), '[]')
    FROM pg_class c JOIN esquemas n ON n.oid = c.relnamespace WHERE c.relkind IN ('v', 'm')),
  'definer', (SELECT coalesce(json_agg(p.oid::regprocedure::text ORDER BY 1), '[]')
    FROM pg_proc p JOIN esquemas n ON n.oid = p.pronamespace WHERE p.prosecdef),
  'app', (SELECT json_build_object('existe', true, 'super', r.rolsuper, 'bypassrls', r.rolbypassrls,
      'dono_de', (SELECT coalesce(jsonb_agg(n.nspname || '.' || c.relname ORDER BY 1), '[]'::jsonb)
                  FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relowner = r.oid)
                 || (SELECT coalesce(jsonb_agg(n.nspname ORDER BY 1), '[]'::jsonb)
                     FROM pg_namespace n WHERE n.nspowner = r.oid))
    FROM pg_roles r WHERE r.rolname = 'jequitiba_app')
);
"""


def _presa_ao_tenant(expr: str | None, coluna: str) -> bool:
    """A expressão exige `<coluna> = current_setting('app.tenant_id')::uuid`?"""
    if not expr:
        return False
    e = " ".join(expr.split())
    return (f"{coluna} = (current_setting('app.tenant_id'::text))::uuid" in e
            or f"{coluna} = (current_setting('app.tenant_id'))::uuid" in e)


def analisar(cat: dict, allowlist: set[str]) -> list[str]:
    erros: list[str] = []
    for t in cat["tabelas"]:
        nome = t["nome"]
        if not t["rls"]:
            erros.append(f"{nome}: RLS desligada (ENABLE ROW LEVEL SECURITY)")
        if not t["force"]:
            erros.append(f"{nome}: falta FORCE ROW LEVEL SECURITY")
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
        if not any(p["permissiva"] and p["comando"] == "*" and _presa_ao_tenant(p["using"], coluna)
                   and _presa_ao_tenant(p["check"] or p["using"], coluna) for p in pols):
            erros.append(f"{nome}: falta a política padrão presa a app.tenant_id em USING e WITH CHECK")
        for p in pols:
            rotulo = f"{nome}: política {p['nome']}"
            if p["permissiva"] and (p["using"] or "").strip() == "true":
                erros.append(f"{rotulo}: USING (true) libera todas as linhas")
            escreve = p["comando"] in {"*", "a", "w"}
            if p["permissiva"] and escreve:
                check = p["check"] if p["check"] is not None else p["using"]
                if not _presa_ao_tenant(check, coluna):
                    erros.append(f"{rotulo}: WITH CHECK permissivo (aceita escrita fora do próprio tenant)")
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
        if app["super"]:
            erros.append(f"papel {APP_ROLE} é superusuário")
        if app["bypassrls"]:
            erros.append(f"papel {APP_ROLE} tem BYPASSRLS")
        for obj in app["dono_de"]:
            erros.append(f"papel {APP_ROLE} é dono de {obj}")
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
