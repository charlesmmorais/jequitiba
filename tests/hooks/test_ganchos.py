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
SHA_ANTIGO = "b" * 40


def _pr(arquivos, comentarios=(), verificacoes=(), base="main", head=SHA):
    return lambda numero, repo=None: {
        "number": 1, "baseRefName": base, "headRefOid": head,
        "files": [{"path": a} for a in arquivos],
        "comments": [{"body": c} for c in comentarios],
        "statusCheckRollup": list(verificacoes),
    }


def _avaliar(cmd, pr=None, ramo="m0/01-governanca", cwd=RAIZ):
    return pm.avaliar(cmd, consultar=pr or _pr([]), ramo_atual=lambda: ramo, padroes=PADROES, cwd=cwd)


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

    def test_caminho_critico_sem_aprovacao_negado(self):
        pr = _pr(["docs/adr/0046-x.md"], verificacoes=self.OK)
        decisao, motivo = _avaliar("gh pr merge 5 --squash", pr)
        self.assertEqual(decisao, "deny")
        self.assertIn("docs/adr/0046-x.md", motivo)

    def test_caminho_critico_com_aprovacao_do_commit_atual_permitido(self):
        pr = _pr([".claude/settings.json"], comentarios=[f"{pm.MARCADOR_APROVACAO}: {SHA}"], verificacoes=self.OK)
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "allow")

    def test_aprovacao_de_commit_antigo_negada(self):
        """Item 1: commit novo invalida a aprovação."""
        pr = _pr([".claude/settings.json"], comentarios=[f"{pm.MARCADOR_APROVACAO}: {SHA_ANTIGO}"],
                 verificacoes=self.OK, head=SHA)
        decisao, motivo = _avaliar("gh pr merge 5 --squash", pr)
        self.assertEqual(decisao, "deny")
        self.assertIn(SHA, motivo)

    def test_aprovacao_sem_sha_completo_negada(self):
        for corpo in [pm.MARCADOR_APROVACAO, f"{pm.MARCADOR_APROVACAO}: \"Aprovado\"",
                      f"{pm.MARCADOR_APROVACAO}: {SHA[:7]}"]:
            pr = _pr(["CLAUDE.md"], comentarios=[corpo], verificacoes=self.OK)
            self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "deny", corpo)

    def test_aprovacao_sha_em_maiusculas_aceita(self):
        pr = _pr(["CLAUDE.md"], comentarios=[f"{pm.MARCADOR_APROVACAO}: {SHA.upper()}"], verificacoes=self.OK)
        self.assertEqual(_avaliar("gh pr merge 5 --squash", pr)[0], "allow")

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


class TestPostagemDoMarcador(unittest.TestCase):
    """Item 2: o agente não posta o marcador de aprovação."""

    M = "Aprovação do revisor registrada: " + SHA

    def test_comentario_inline_negado(self):
        for cmd in [f'gh pr comment 4 --body "{self.M}"', f"gh pr review 4 --approve -b '{self.M}'",
                    f'gh issue comment 4 --body "{self.M}"', f'gh pr edit 4 --body "{self.M}"',
                    f"gh api repos/o/r/issues/4/comments -f body='{self.M}'",
                    f"curl -X POST https://api.github.com/repos/o/r/issues/4/comments -d 'body={self.M}'"]:
            self.assertEqual(_avaliar(cmd)[0], "deny", cmd)

    def test_marcador_sem_acento_ou_em_maiusculas_negado(self):
        self.assertEqual(_avaliar(f'gh pr comment 4 --body "APROVACAO DO REVISOR REGISTRADA: {SHA}"')[0], "deny")

    def test_marcador_em_arquivo_negado(self):
        with tempfile.TemporaryDirectory() as d:
            arq = Path(d) / "corpo.md"
            arq.write_text("Texto\n" + self.M + "\n", encoding="utf-8")
            for cmd in [f"gh pr comment 4 --body-file {arq.name}", f"gh pr comment 4 -F {arq.name}",
                        f"gh pr review 4 --comment --body-file={arq.name}",
                        f"gh api repos/o/r/issues/4/comments -F body=@{arq.name}",
                        f"gh api repos/o/r/issues/4/comments --input {arq.name}"]:
                self.assertEqual(_avaliar(cmd, cwd=Path(d))[0], "deny", cmd)

    def test_corpo_pela_entrada_padrao_negado(self):
        for cmd in ["gh pr comment 4 --body-file -", "gh api repos/o/r/issues/4/comments --input -"]:
            self.assertEqual(_avaliar(cmd)[0], "deny", cmd)

    def test_arquivo_inexistente_negado(self):
        self.assertEqual(_avaliar("gh pr comment 4 --body-file nao-existe.md")[0], "deny")

    def test_comentario_comum_permitido(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "corpo.md").write_text("Ajustes feitos.", encoding="utf-8")
            for cmd in ['gh pr comment 4 --body "Ajustes feitos no portão."', "gh pr comment 4 --body-file corpo.md",
                        "gh pr create --base main --body-file corpo.md", "gh api repos/o/r/pulls/4"]:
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
