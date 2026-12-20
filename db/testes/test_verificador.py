"""Testes do verificador de migrações (F05 do M0; seção 11; critério C3).

Cada caso copia as migrações reais e acrescenta uma migração com um defeito; o
verificador tem de reprovar com o apontamento certo. Um só contêiner PostgreSQL para
todos os casos; cada caso usa um banco novo. Rodam com
`python -m unittest discover -s db/testes` (chamado por scripts/check.py).
"""
from __future__ import annotations

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RAIZ / "db"))
import verificar_migracoes as vm  # noqa: E402

MIGRACOES = RAIZ / "db" / "migrations"

NEGOCIO_OK = """
SET ROLE jequitiba_owner;
CREATE TABLE jequitiba.coisa (id uuid PRIMARY KEY DEFAULT uuidv7(), tenant_id uuid NOT NULL);
ALTER TABLE jequitiba.coisa ENABLE ROW LEVEL SECURITY;
ALTER TABLE jequitiba.coisa FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON jequitiba.coisa
  USING (tenant_id = current_setting('app.tenant_id')::uuid)
  WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);
RESET ROLE;
"""


class TestVerificador(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        try:
            cls.banco = vm.Banco()
        except vm.Indisponivel as e:  # ferramenta ausente é falha, nunca teste pulado
            raise AssertionError(f"verificador indisponível: {e}") from e

    @classmethod
    def tearDownClass(cls):
        cls.banco.fechar()

    def verificar(self, extra: str | None, allowlist: set[str] = frozenset()) -> list[str]:
        with tempfile.TemporaryDirectory() as d:
            pasta = Path(d)
            for arq in MIGRACOES.glob("*.sql"):
                shutil.copy(arq, pasta / arq.name)
            if extra is not None:
                (pasta / "299912312359_caso.sql").write_text(extra, encoding="utf-8")
            return vm.verificar(self.banco, pasta, set(allowlist))

    def reprova(self, extra: str, trecho: str, allowlist: set[str] = frozenset()):
        erros = self.verificar(extra, allowlist)
        self.assertTrue(any(trecho in e for e in erros), f"esperado {trecho!r} em {erros}")

    def test_migracoes_reais_aprovadas(self):
        self.assertEqual(self.verificar(None), [])

    def test_tabela_de_negocio_correta_aprovada(self):
        self.assertEqual(self.verificar(NEGOCIO_OK), [])

    def test_tabela_com_tenant_sem_politica(self):
        self.reprova(NEGOCIO_OK.replace(
            "CREATE POLICY tenant_isolation ON jequitiba.coisa\n  USING (tenant_id = current_setting('app.tenant_id')::uuid)\n"
            "  WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);\n", ""),
            "jequitiba.coisa: tabela sem política de linha")

    def test_sem_force(self):
        self.reprova(NEGOCIO_OK.replace("ALTER TABLE jequitiba.coisa FORCE ROW LEVEL SECURITY;\n", ""),
                     "jequitiba.coisa: falta FORCE ROW LEVEL SECURITY")

    def test_sem_rls(self):
        self.reprova("SET ROLE jequitiba_owner; CREATE TABLE jequitiba.solta (tenant_id uuid); RESET ROLE;",
                     "jequitiba.solta: RLS desligada")

    def test_tabela_de_negocio_sem_tenant_id(self):
        self.reprova("""SET ROLE jequitiba_owner;
CREATE TABLE jequitiba.sem_tenant (id uuid PRIMARY KEY);
ALTER TABLE jequitiba.sem_tenant ENABLE ROW LEVEL SECURITY;
ALTER TABLE jequitiba.sem_tenant FORCE ROW LEVEL SECURITY;
RESET ROLE;""", "jequitiba.sem_tenant: tabela sem tenant_id e sem comentário")

    def test_with_check_permissivo(self):
        self.reprova(NEGOCIO_OK + """
CREATE POLICY escreve_tudo ON jequitiba.coisa FOR INSERT WITH CHECK (true);""",
                     "política escreve_tudo: WITH CHECK permissivo")

    def test_with_check_de_outro_tenant(self):
        self.reprova(NEGOCIO_OK.replace(
            "WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);",
            "WITH CHECK (tenant_id IS NOT NULL);"), "WITH CHECK permissivo")

    def test_using_true(self):
        self.reprova(NEGOCIO_OK + "\nCREATE POLICY le_tudo ON jequitiba.coisa FOR SELECT USING (true);",
                     "política le_tudo: USING fora da forma canônica (true)")

    def test_view_sem_security_invoker(self):
        self.reprova(NEGOCIO_OK + "\nCREATE VIEW jequitiba.v AS SELECT id FROM jequitiba.coisa;",
                     "jequitiba.v: view sem security_invoker")

    def test_view_com_security_invoker_aprovada(self):
        self.assertEqual(self.verificar(
            NEGOCIO_OK + "\nSET ROLE jequitiba_owner;\n"
            "CREATE VIEW jequitiba.v WITH (security_invoker = true) AS SELECT id FROM jequitiba.coisa;\nRESET ROLE;"),
            [])

    def test_security_definer_fora_da_allowlist(self):
        funcao = "CREATE FUNCTION jequitiba.f(x int) RETURNS int LANGUAGE sql SECURITY DEFINER AS 'SELECT x';"
        self.reprova(funcao, "jequitiba.f(integer): SECURITY DEFINER fora")
        self.assertEqual(self.verificar(funcao, {"jequitiba.f(integer)"}), [])

    def test_app_dono_de_tabela(self):
        self.reprova(NEGOCIO_OK + "\nALTER TABLE jequitiba.coisa OWNER TO jequitiba_app;",
                     "papel jequitiba_app é dono de jequitiba.coisa")

    def test_app_com_bypassrls(self):
        try:
            self.reprova("ALTER ROLE jequitiba_app BYPASSRLS;", "papel jequitiba_app tem BYPASSRLS")
        finally:  # papéis são do cluster: desfaz para os outros casos
            self.banco.psql("postgres", "ALTER ROLE jequitiba_app NOBYPASSRLS;")

    def test_migracao_que_falha_ao_aplicar(self):
        self.reprova("CREATE TABLE jequitiba.x (", "falhou ao aplicar")


    # Falsos negativos achados pela revisão do revisor-rls (F05): todos têm de reprovar.

    def test_or_true_na_politica_padrao(self):
        self.reprova(NEGOCIO_OK.replace(
            "WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);",
            "WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid OR true);").replace(
            "USING (tenant_id = current_setting('app.tenant_id')::uuid)\n",
            "USING (tenant_id = current_setting('app.tenant_id')::uuid OR true)\n"),
            "falta a política padrão")

    def test_select_com_using_1_igual_1(self):
        self.reprova(NEGOCIO_OK + "\nCREATE POLICY le ON jequitiba.coisa FOR SELECT USING (1 = 1);",
                     "política le: USING fora da forma canônica")

    def test_delete_cruzado(self):
        self.reprova(NEGOCIO_OK + "\nCREATE POLICY apaga ON jequitiba.coisa FOR DELETE USING (tenant_id IS NOT NULL);",
                     "política apaga: USING fora da forma canônica")

    def test_app_membro_do_dono(self):
        try:
            self.reprova("GRANT jequitiba_owner TO jequitiba_app;", "participa de jequitiba_owner")
        finally:
            self.banco.psql("postgres", "REVOKE jequitiba_owner FROM jequitiba_app;")

    def test_app_com_createrole(self):
        try:
            self.reprova("ALTER ROLE jequitiba_app CREATEROLE;", "tem CREATEROLE")
        finally:
            self.banco.psql("postgres", "ALTER ROLE jequitiba_app NOCREATEROLE;")

    def test_app_com_truncate(self):
        self.reprova(NEGOCIO_OK + "\nGRANT ALL ON jequitiba.coisa TO jequitiba_app;", "tem TRUNCATE")

    def test_app_cria_no_esquema(self):
        self.reprova("GRANT CREATE ON SCHEMA jequitiba TO jequitiba_app;", "pode criar objetos no esquema jequitiba")

    def test_tabela_com_dono_errado_e_fora_do_esquema(self):
        sql = NEGOCIO_OK.replace("SET ROLE jequitiba_owner;\n", "").replace("jequitiba.coisa", "public.coisa")
        erros = self.verificar(sql)
        self.assertTrue(any("public.coisa: esquema fora" in e for e in erros), erros)
        self.assertTrue(any("public.coisa: dono postgres" in e for e in erros), erros)

    def test_unlogged(self):
        self.reprova(NEGOCIO_OK.replace("CREATE TABLE jequitiba.coisa", "CREATE UNLOGGED TABLE jequitiba.coisa"),
                     "UNLOGGED fora da lista")

    def test_politica_padrao_sem_with_check(self):
        self.reprova(NEGOCIO_OK.replace("\n  WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);", ";"),
                     "falta a política padrão (FOR ALL) com USING e WITH CHECK canônicos explícitos")

    def test_insert_sem_with_check_canonico(self):
        self.reprova(NEGOCIO_OK + "\nCREATE POLICY ins ON jequitiba.coisa FOR INSERT WITH CHECK (tenant_id IS NOT NULL);",
                     "política ins: WITH CHECK permissivo")


if __name__ == "__main__":
    unittest.main()
