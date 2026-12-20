"""Testes dos ganchos do agente (critério C5 e ADR 0041).

Rodam com `python -m unittest discover -s tests/hooks` (chamado por scripts/check.py).
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
GANCHOS = RAIZ / ".claude" / "hooks"
sys.path.insert(0, str(GANCHOS))

import _comum  # noqa: E402
import portao_merge as pm  # noqa: E402
import pos_edicao  # noqa: E402

PADROES = _comum.padroes_codeowners(RAIZ)


SHA = "a" * 40


def _pr(arquivos, comentarios=(), verificacoes=(), base="main", sha=SHA):
    return lambda numero, repo=None: {
        "number": 1, "baseRefName": base, "headRefOid": sha,
        "files": [{"path": a} for a in arquivos],
        "comments": [{"body": c} for c in comentarios],
        "statusCheckRollup": list(verificacoes),
    }


# Governança neutra (sem autonomia, sem checks obrigatórios): comportamento do adendo 2.
GOV_ADENDO_2 = {"autonomia_merge_criticos": False, "checks_obrigatorios": [], "aprovacoes": {}}


def _avaliar(cmd, pr=None, ramo="m0/01-governanca", cwd=RAIZ, gov=None):
    return pm.avaliar(cmd, consultar=pr or _pr([]), ramo_atual=lambda: ramo, padroes=PADROES, cwd=cwd,
                      gov=GOV_ADENDO_2 if gov is None else gov)


class TestCaminhosCriticos(unittest.TestCase):
    def test_codeowners_lido(self):
        self.assertIn("/docs/adr/", PADROES)

    def test_casamento(self):
        for c in ["docs/adr/0041-x.md", ".claude/settings.json", "CLAUDE.md", "./CLAUDE.md",
                  ".github/workflows/ci.yml", "crates/core/src/platform/tenancy.rs", "policies/base.cedar"]:
            self.assertTrue(_comum.caminho_critico(c, PADROES), c)
        for c in ["docs/marcos/M0.md", "crates/core/src/work/case.rs", "README.md", "claude/x", "docs/CLAUDE.md"]:
            self.assertFalse(_comum.caminho_critico(c, PADROES), c)


class TestPush(unittest.TestCase):
    def test_push_forcado_negado(self):
        for cmd in ["git push --force origin m0/x", "git push -f", "git push --force-with-lease",
                    "git -C . push -f origin x", "git push origin +m0/x", "git push -uf origin x"]:
            self.assertEqual(_avaliar(cmd)[0], "deny", cmd)

    def test_push_para_main_negado(self):
        for cmd in ["git push origin main", "git push -u origin HEAD:main", "git push origin x:refs/heads/main",
                    "git -C /repo push origin main", "git status && git push origin main"]:
            self.assertEqual(_avaliar(cmd)[0], "deny", cmd)

    def test_push_sem_argumento_estando_na_main_negado(self):
        self.assertEqual(_avaliar("git push", ramo="main")[0], "deny")

    def test_push_de_ramo_permitido(self):
        for cmd in ["git push -u origin m0/01-governanca", "git push", "git push origin docs/main-notes",
                    "git push --follow-tags origin m0/x"]:
            self.assertEqual(_avaliar(cmd)[0], "allow", cmd)


class TestMerge(unittest.TestCase):
    OK = [{"name": "check", "status": "COMPLETED", "conclusion": "SUCCESS"}]

    def test_exige_squash(self):
        self.assertEqual(_avaliar("gh pr merge 5")[0], "deny")
        self.assertEqual(_avaliar("gh pr merge 5 --merge")[0], "deny")

    def test_opcoes_proibidas(self):
        for op in ["--admin", "--rebase", "--auto"]:
            self.assertEqual(_avaliar(f"gh pr merge 5 --squash {op}")[0], "deny", op)

    def test_sem_caminho_critico_com_verificacoes_ok(self):
        pr = _pr(["docs/marcos/M0.md"], verificacoes=self.OK)
        self.assertEqual(_avaliar("gh pr merge 5 --squash --delete-branch", pr)[0], "allow")

    def test_verificacao_falhando_negada(self):
        pr = _pr(["docs/marcos/M0.md"], verificacoes=[{"name": "ci", "status": "COMPLETED", "conclusion": "FAILURE"}])
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "deny")

    def test_verificacao_pendente_negada(self):
        pr = _pr(["docs/marcos/M0.md"], verificacoes=[{"name": "ci", "status": "IN_PROGRESS", "conclusion": ""}])
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "deny")

    def test_caminho_critico_sempre_negado_ao_agente(self):
        """Adendo 2 do ADR 0041: PR com caminho crítico é mesclado só pelo revisor, no GitHub."""
        for arquivo in ["db/migrations/202612190000_x.sql", "policies/base.cedar", "crates/crypto/src/lib.rs",
                        "deploy/openbao/politica.hcl", ".claude/settings.json", "CLAUDE.md"]:
            pr = _pr(["docs/marcos/M0.md", arquivo], verificacoes=self.OK)
            decisao, motivo = _avaliar("gh pr merge 5 --squash", pr)
            self.assertEqual(decisao, "deny", arquivo)
            self.assertIn(arquivo, motivo)
            self.assertIn("revisor", motivo)

    def test_comentario_de_aprovacao_nao_libera_mais(self):
        """O marcador antigo não tem mais efeito: nenhum comentário libera merge de caminho crítico."""
        pr = _pr(["CLAUDE.md"], comentarios=[f"Aprovação do revisor registrada: {SHA}"], verificacoes=self.OK)
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "deny")

    def test_base_diferente_de_main_negada(self):
        pr = _pr(["README.md"], verificacoes=self.OK, base="develop")
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "deny")

    def test_falha_na_consulta_nega(self):
        def falha(numero, repo=None):
            raise RuntimeError("sem rede")
        self.assertEqual(_avaliar("gh pr merge 5 --squash", falha)[0], "deny")

    def test_repo_nao_e_confundido_com_numero(self):
        vistos = {}

        def consulta(numero, repo=None):
            vistos.update(numero=numero, repo=repo)
            return _pr([], verificacoes=self.OK)(numero, repo)
        _avaliar("gh pr merge --repo dono/repo --squash 7", consulta)
        self.assertEqual(vistos, {"numero": "7", "repo": "dono/repo"})


class TestComentarios(unittest.TestCase):
    """Sem o marcador, comentar e consultar a API não passam mais pelo portão."""

    def test_comentarios_e_api_permitidos(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "corpo.md").write_text("Ajustes feitos.", encoding="utf-8")
            for cmd in ['gh pr comment 4 --body "Ajustes feitos no portão."', "gh pr comment 4 --body-file corpo.md",
                        "gh pr comment 4 --body-file -", "gh pr create --base main --body-file corpo.md",
                        "gh api repos/o/r/pulls/4", "gh pr review 4 --comment -b ok"]:
                self.assertEqual(_avaliar(cmd, cwd=Path(d))[0], "allow", cmd)


class TestGovernanca(unittest.TestCase):
    """Item 3: o shell não grava em .claude/ nem em CLAUDE.md."""

    def test_escrita_negada(self):
        for cmd in ["sed -i 's/a/b/' .claude/settings.json", "echo x > CLAUDE.md", "echo x >> ./CLAUDE.md",
                    "printf '{}' | tee .claude/settings.json", "mv /tmp/x .claude/hooks/portao_merge.py",
                    "cp outro.json .claude/settings.json", "rm -rf .claude", "rm CLAUDE.md",
                    "git checkout -- .claude/settings.json", "git restore CLAUDE.md",
                    "touch .claude/hooks/novo.py", "perl -pi -e 's/a/b/' CLAUDE.md",
                    "python -c \"open('.claude/settings.json','w').write('{}')\"",
                    "python - <<'EOF'\np='CLAUDE.md'\nopen(p,'w').write('x')\nEOF",
                    "python - <<'EOF'\nfrom pathlib import Path\nPath('.claude/x').write_text('y')\nEOF"]:
            self.assertEqual(_avaliar(cmd)[0], "deny", cmd)

    def test_leitura_permitida(self):
        for cmd in ["cat CLAUDE.md", "grep -n deny .claude/settings.json", "git add .claude CLAUDE.md",
                    "git diff -- .claude", "ls .claude/hooks", "python -m json.tool .claude/settings.json",
                    "sed -n '1,20p' CLAUDE.md"]:
            self.assertEqual(_avaliar(cmd)[0], "allow", cmd)

    def test_settings_pede_confirmacao_para_editar_governanca(self):
        cfg = json.loads((RAIZ / ".claude" / "settings.json").read_text(encoding="utf-8"))
        ask = set(cfg["permissions"]["ask"])
        for regra in ["Edit(/.claude/**)", "Write(/.claude/**)", "Edit(/CLAUDE.md)", "Write(/CLAUDE.md)"]:
            self.assertIn(regra, ask)


class TestConfiguracaoDoRepositorio(unittest.TestCase):
    def test_pede_confirmacao(self):
        for cmd in ["gh repo edit dono/repo --visibility private",
                    "gh api -X POST repos/dono/repo/rulesets --input -",
                    "gh api --method DELETE repos/dono/repo/rulesets/1",
                    "gh api -X PATCH repos/dono/repo --input -"]:
            self.assertEqual(_avaliar(cmd)[0], "ask", cmd)

    def test_leitura_permitida(self):
        for cmd in ["gh api repos/dono/repo/rulesets", "gh pr view 3 --json state", "gh pr comment 3 --body x"]:
            self.assertEqual(_avaliar(cmd)[0], "allow", cmd)


def _gh_falso(pr, arquivos, check_runs=(), statuses=(), abertos=None):
    """Simula `gh api` (REST) para `_consultar_pr`, registrando os caminhos pedidos."""
    pedidos = []

    def gh(caminho):
        pedidos.append(caminho)
        if "/pulls?state=open" in caminho:
            return abertos if abertos is not None else [pr]
        if caminho.endswith(f"/pulls/{pr['number']}"):
            return pr
        if "/files?" in caminho:
            pagina = int(caminho.rsplit("page=", 1)[1])
            return arquivos[(pagina - 1) * 100: pagina * 100]
        if "/check-runs?" in caminho:
            return {"check_runs": list(check_runs)}
        if caminho.endswith("/status"):
            return {"statuses": list(statuses)}
        if "/comments?" in caminho:
            return []
        raise AssertionError(caminho)

    return gh, pedidos


class TestConsultaRest(unittest.TestCase):
    """A sessão de nuvem não tem GraphQL: o portão consulta o pull request pela API REST."""

    PR = {"number": 7, "base": {"ref": "main"}, "head": {"sha": SHA}}

    def test_mapeia_para_o_formato_do_gh_pr_view(self):
        gh, _ = _gh_falso(
            self.PR, [{"filename": "docs/marcos/M0.md"}],
            check_runs=[{"name": "ci", "status": "completed", "conclusion": "success"}],
            statuses=[{"context": "externo", "state": "success"}])
        pr = pm._consultar_pr("7", "dono/repo", gh=gh)
        self.assertEqual(pr["baseRefName"], "main")
        self.assertEqual(pr["files"], [{"path": "docs/marcos/M0.md"}])
        self.assertEqual(pm._verificacoes_ok(pr["statusCheckRollup"]), (True, ""))

    def test_verificacao_pendente_ou_falhando_nega(self):
        for run in [{"name": "ci", "status": "in_progress", "conclusion": None},
                    {"name": "ci", "status": "completed", "conclusion": "failure"}]:
            gh, _ = _gh_falso(self.PR, [{"filename": "README.md"}], check_runs=[run])
            consultar = lambda n, r=None, gh=gh: pm._consultar_pr(n, "dono/repo", gh=gh)  # noqa: E731
            self.assertEqual(_avaliar("gh pr merge 7 --squash", consultar)[0], "deny", run)
        gh, _ = _gh_falso(self.PR, [{"filename": "README.md"}], statuses=[{"context": "x", "state": "pending"}])
        consultar = lambda n, r=None: pm._consultar_pr(n, "dono/repo", gh=gh)  # noqa: E731
        self.assertEqual(_avaliar("gh pr merge 7 --squash", consultar)[0], "deny")

    def test_caminho_critico_na_segunda_pagina_nega(self):
        arquivos = [{"filename": f"docs/x{i}.md"} for i in range(100)] + [{"filename": "policies/a.cedar"}]
        gh, pedidos = _gh_falso(self.PR, arquivos)
        consultar = lambda n, r=None: pm._consultar_pr(n, "dono/repo", gh=gh)  # noqa: E731
        self.assertEqual(_avaliar("gh pr merge 7 --squash", consultar)[0], "deny")
        self.assertTrue(any("page=2" in p for p in pedidos))

    def test_sem_numero_usa_o_pr_aberto_do_ramo(self):
        gh, pedidos = _gh_falso(self.PR, [])
        pr = pm._consultar_pr(None, "dono/repo", gh=gh, ramo=lambda: "m0/02-x")
        self.assertEqual(pr["number"], 7)
        self.assertIn("repos/dono/repo/pulls?state=open&head=dono:m0/02-x", pedidos)
        gh, _ = _gh_falso(self.PR, [], abertos=[])
        with self.assertRaises(RuntimeError):
            pm._consultar_pr(None, "dono/repo", gh=gh, ramo=lambda: "m0/02-x")

    def test_entrada_invalida_falha_fechado(self):
        gh, _ = _gh_falso(self.PR, [])
        for numero, repo in [("7;rm", "dono/repo"), ("7", "dono/repo/../x"), ("abc", "dono/repo")]:
            with self.assertRaises(RuntimeError):
                pm._consultar_pr(numero, repo, gh=gh)

    def test_erro_da_api_nega_o_merge(self):
        def gh(caminho):
            raise RuntimeError("HTTP 403")
        consultar = lambda n, r=None: pm._consultar_pr(n, "dono/repo", gh=gh)  # noqa: E731
        self.assertEqual(_avaliar("gh pr merge 7 --squash", consultar)[0], "deny")


class TestMergePelaApi(unittest.TestCase):
    """Merge por `gh api -X PUT …/pulls/<n>/merge` segue as mesmas regras do `gh pr merge`."""

    OK = "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=squash"

    def test_squash_sem_caminho_critico_e_verde_permitido(self):
        visto = {}

        def consultar(n, r=None):
            visto.update(numero=n, repo=r)
            return _pr(["docs/marcos/M0.md"])(n, r)

        self.assertEqual(_avaliar(self.OK, consultar)[0], "allow")
        self.assertEqual(visto, {"numero": "7", "repo": "dono/repo"})

    def test_caminho_critico_ou_verificacao_ruim_negado(self):
        self.assertEqual(_avaliar(self.OK, _pr(["policies/a.cedar"]))[0], "deny")
        ruim = [{"name": "ci", "status": "COMPLETED", "conclusion": "FAILURE"}]
        self.assertEqual(_avaliar(self.OK, _pr(["README.md"], verificacoes=ruim))[0], "deny")

    def test_forma_errada_negada(self):
        for cmd in [
            "gh api -X PUT repos/dono/repo/pulls/7/merge",
            "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=merge",
            "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=rebase",
            "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=squash -f merge_method=merge",
            "gh api repos/dono/repo/pulls/7/merge -f merge_method=squash",
            "gh api -X PUT repos/dono/repo/pulls/x/merge -f merge_method=squash",
            "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=squash --input arq.json",
            "gh api -X PUT repos/dono/repo/pulls/7/ccr/auto_merge -f merge_method=squash",
        ]:
            self.assertEqual(_avaliar(cmd, _pr(["README.md"]))[0], "deny", cmd)

    def test_leitura_do_pull_request_nao_e_merge(self):
        for cmd in ["gh api repos/dono/repo/pulls/7", "gh api repos/dono/repo/pulls/7/files"]:
            self.assertEqual(_avaliar(cmd)[0], "allow", cmd)


class TestAdendo3(unittest.TestCase):
    """ADR 0041, adendo 3: autonomia de merge na fase de construção, até o M10."""

    CHECKS = ["verificacao (make check)", "segredos (gitleaks)", "validador de pacotes (Windows)",
              "perfil compose (make dev + make dev-teste)"]
    VERDES = [{"name": n, "status": "COMPLETED", "conclusion": "SUCCESS"} for n in CHECKS]
    GOV = {"autonomia_merge_criticos": True, "checks_obrigatorios": CHECKS,
           "aprovacoes": {"todos_criticos": ["revisor-seguranca"], "db/": ["revisor-rls"]}}
    CMD = "gh api -X PUT repos/dono/repo/pulls/7/merge -f merge_method=squash"

    @staticmethod
    def marcador(revisor, sha=SHA):
        return f"Revisão sem achado aberto.\n<!-- {revisor}: aprovado {sha} -->"

    def avaliar(self, arquivos, comentarios=(), verificacoes=None, gov=None):
        pr = _pr(arquivos, comentarios=comentarios, verificacoes=self.VERDES if verificacoes is None else verificacoes)
        return _avaliar(self.CMD, pr, gov=self.GOV if gov is None else gov)

    def test_arquivo_de_governanca_do_repositorio_e_valido(self):
        gov = pm.governanca(RAIZ)
        self.assertIs(gov["autonomia_merge_criticos"], True)
        self.assertEqual(gov["checks_obrigatorios"], self.CHECKS)

    def test_critico_com_aprovacao_do_commit_atual_e_permitido(self):
        self.assertEqual(self.avaliar(["policies/a.cedar"], [self.marcador("revisor-seguranca")])[0], "allow")

    def test_critico_sem_aprovacao_e_negado(self):
        decisao, motivo = self.avaliar(["policies/a.cedar"])
        self.assertEqual(decisao, "deny")
        self.assertIn("revisor-seguranca", motivo)

    def test_aprovacao_de_outro_commit_nao_vale(self):
        velho = "b" * 40
        self.assertEqual(self.avaliar(["CLAUDE.md"], [self.marcador("revisor-seguranca", velho)])[0], "deny")

    def test_migracao_exige_tambem_o_revisor_rls(self):
        so_seguranca = [self.marcador("revisor-seguranca")]
        decisao, motivo = self.avaliar(["db/migrations/x.sql"], so_seguranca)
        self.assertEqual(decisao, "deny")
        self.assertIn("revisor-rls", motivo)
        ambos = so_seguranca + [self.marcador("revisor-rls")]
        self.assertEqual(self.avaliar(["db/migrations/x.sql"], ambos)[0], "allow")

    def test_marcador_malformado_nao_vale(self):
        for texto in [f"revisor-seguranca: aprovado {SHA}", f"<!-- revisor-seguranca: aprovado {SHA[:39]} -->",
                      f"<!-- revisor-seguranca: APROVADO-ish {SHA} -->"]:
            self.assertEqual(self.avaliar(["policies/a.cedar"], [texto])[0], "deny", texto)

    def test_check_obrigatorio_ausente_nega_mesmo_sem_caminho_critico(self):
        tres = self.VERDES[:3]
        decisao, motivo = self.avaliar(["README.md"], verificacoes=tres)
        self.assertEqual(decisao, "deny")
        self.assertIn("perfil compose", motivo)

    def test_sem_autonomia_volta_o_adendo_2(self):
        gov = dict(self.GOV, autonomia_merge_criticos=False)
        decisao, motivo = self.avaliar(["policies/a.cedar"], [self.marcador("revisor-seguranca")], gov=gov)
        self.assertEqual(decisao, "deny")
        self.assertIn("adendo 2", motivo)

    def test_governanca_ausente_falha_fechada(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIs(pm.governanca(Path(d))["autonomia_merge_criticos"], False)


class TestSaidaDoGancho(unittest.TestCase):
    def _rodar(self, script, evento):
        return subprocess.run([sys.executable, str(GANCHOS / script)], input=json.dumps(evento),
                              capture_output=True, text=True, encoding="utf-8", cwd=RAIZ)

    def test_portao_emite_json_de_negacao(self):
        r = self._rodar("portao_merge.py", {"tool_name": "Bash", "tool_input": {"command": "git push -f"}})
        self.assertEqual(r.returncode, 0)
        saida = json.loads(r.stdout)["hookSpecificOutput"]
        self.assertEqual(saida["permissionDecision"], "deny")
        self.assertEqual(saida["hookEventName"], "PreToolUse")

    def test_portao_silencioso_quando_permitido(self):
        r = self._rodar("portao_merge.py", {"tool_name": "Bash", "tool_input": {"command": "git status"}})
        self.assertEqual((r.returncode, r.stdout.strip()), (0, ""))

    def test_pos_edicao_ignora_arquivo_fora_do_projeto(self):
        with tempfile.NamedTemporaryFile(suffix=".rs", delete=False) as f:
            caminho = f.name
        r = self._rodar("pos_edicao.py", {"tool_name": "Edit", "tool_input": {"file_path": caminho}})
        self.assertEqual(r.returncode, 0)


class TestEncerrar(unittest.TestCase):
    """Critério C5: o agente não encerra a tarefa com a verificação falhando."""

    def _repo(self, d: Path, codigo_check: int) -> Path:
        subprocess.run(["git", "init", "-q", str(d)], check=True)
        (d / "scripts").mkdir()
        (d / "scripts" / "check.py").write_text(f"import sys\nprint('verificação simulada')\nsys.exit({codigo_check})\n",
                                                encoding="utf-8")
        return d

    def _encerrar(self, raiz: Path):
        import os
        env = dict(os.environ, CLAUDE_PROJECT_DIR=str(raiz))
        return subprocess.run([sys.executable, str(GANCHOS / "encerrar.py")], input=json.dumps({"stop_hook_active": False}),
                              capture_output=True, text=True, encoding="utf-8", env=env)

    def test_bloqueia_com_verificacao_falhando(self):
        with tempfile.TemporaryDirectory() as d:
            r = self._encerrar(self._repo(Path(d), 1))
            self.assertEqual(r.returncode, 2)
            self.assertIn("falhou", r.stderr)

    def test_libera_com_verificacao_verde(self):
        with tempfile.TemporaryDirectory() as d:
            r = self._encerrar(self._repo(Path(d), 0))
            self.assertEqual(r.returncode, 0)


class TestPosEdicao(unittest.TestCase):
    def test_pacote_valido_passa(self):
        self.assertEqual(pos_edicao.verificar("pacotes/exemplos/br.gov.exemplo.contratacao-tic-14133/pacote.yaml", RAIZ), [])

    def test_pacote_invalido_falha(self):
        with tempfile.TemporaryDirectory() as d:
            raiz = Path(d)
            pacote = raiz / "pacotes" / "exemplos" / "quebrado"
            pacote.mkdir(parents=True)
            (pacote / "pacote.yaml").write_text("apiVersion: errado\n", encoding="utf-8")
            esq = raiz / "sdk" / "esquema"
            esq.mkdir(parents=True)
            for nome in ("pacote.schema.json", "validar_pacote.py"):
                (esq / nome).write_bytes((RAIZ / "sdk" / "esquema" / nome).read_bytes())
            falhas = pos_edicao.verificar("pacotes/exemplos/quebrado/pacote.yaml", raiz)
            self.assertTrue(falhas)

    def test_markdown_comum_nao_verifica(self):
        self.assertEqual(pos_edicao.verificar("docs/marcos/M0.md", RAIZ), [])


if __name__ == "__main__":
    unittest.main()
