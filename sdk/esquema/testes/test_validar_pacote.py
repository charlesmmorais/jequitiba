"""Testes do validador de pacotes (fase L1 do M0-P; AC01).

Rodam com `python -m unittest discover -s sdk/esquema/testes` (chamado por
scripts/check.py). Cada caso inválido parte de uma cópia do pacote 14133 com um
defeito introduzido; o pacote original fica intacto.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[3]
VALIDADOR = RAIZ / "sdk" / "esquema" / "validar_pacote.py"
ESQUEMA = RAIZ / "sdk" / "esquema" / "pacote.schema.json"
EXEMPLOS = RAIZ / "pacotes" / "exemplos"
P14133 = EXEMPLOS / "br.gov.exemplo.contratacao-tic-14133"
PESTATAL = EXEMPLOS / "br.gov.exemplo.contratacao-tic-estatal-13303"
INVALIDOS = Path(__file__).resolve().parent / "invalidos"


def validar(pasta: Path, esquema: Path = ESQUEMA) -> subprocess.CompletedProcess:
    return subprocess.run([sys.executable, str(VALIDADOR), str(pasta), str(esquema)],
                          capture_output=True, text=True, encoding="utf-8", errors="replace")


class Base(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.pacote = Path(self._tmp.name) / "pacote"
        shutil.copytree(P14133, self.pacote)

    def tearDown(self):
        self._tmp.cleanup()

    def editar(self, rel: str, antes: str, depois: str):
        arq = self.pacote / rel
        texto = arq.read_text(encoding="utf-8")
        self.assertIn(antes, texto, f"trecho não encontrado em {rel}")
        arq.write_text(texto.replace(antes, depois, 1), encoding="utf-8")

    def reprovado(self, esperado: str) -> str:
        r = validar(self.pacote)
        saida = r.stdout + r.stderr
        self.assertEqual(r.returncode, 1, saida)
        self.assertIn("REPROVADO", r.stdout)
        self.assertNotIn("Traceback", saida)
        self.assertIn(esperado, saida)
        return saida


class TestAprovados(unittest.TestCase):
    def test_ac01_os_dois_pacotes_de_referencia_passam(self):
        for pasta in (P14133, PESTATAL):
            r = validar(pasta)
            self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
            self.assertIn("APROVADO", r.stdout)


class TestManifestoInvalido(Base):
    def test_ac01_manifesto_minimo_invalido_sem_traceback(self):
        r = validar(INVALIDOS / "manifesto-apiversion-errado")
        saida = r.stdout + r.stderr
        self.assertEqual(r.returncode, 1, saida)
        self.assertNotIn("Traceback", saida)
        self.assertIn("REPROVADO", r.stdout)
        # caminho do erro: a raiz (campos obrigatórios) e a propriedade estranha
        self.assertIn("manifesto: (raiz):", saida)
        self.assertIn("'format' is a required property", saida)
        self.assertIn("apiVersion", saida)
        # a análise semântica não rodou: nenhum apontamento de arquivo
        self.assertNotIn("arquivo", saida)

    def test_ac01_erro_de_esquema_traz_o_caminho_do_campo(self):
        self.editar("pacote.yaml", "kind: content", "kind: 42")
        self.reprovado("manifesto: kind:")

    def test_manifesto_yaml_malformado(self):
        (self.pacote / "pacote.yaml").write_text("format: [aberto\n", encoding="utf-8")
        self.reprovado("pacote.yaml: YAML inválido na linha")

    def test_manifesto_ausente(self):
        (self.pacote / "pacote.yaml").unlink()
        self.reprovado("pacote.yaml: arquivo não encontrado")

    def test_manifesto_que_nao_e_mapeamento(self):
        (self.pacote / "pacote.yaml").write_text("- um\n- dois\n", encoding="utf-8")
        self.reprovado("pacote.yaml: o conteúdo não é um mapeamento YAML")


class TestAnaliseSemantica(Base):
    def test_ac01_referencia_ausente(self):
        (self.pacote / "modelos" / "dfd.md").unlink()
        self.reprovado("arquivo listado e ausente: modelos/dfd.md")

    def test_ac01_variavel_desconhecida(self):
        self.editar("modelos/dfd.md", "\n## ", "\n{{ variavel_inventada }}\n\n## ")
        self.reprovado("modelos/dfd.md: variável usada e não declarada: variavel_inventada")

    def test_ac01_secao_inexistente(self):
        self.editar("checklists/etp.yaml", "sections: [s01,", "sections: [s99, s01,")
        self.reprovado("regra")
        self.reprovado("cita seção inexistente: s99")

    def test_ac01_codigo_em_pacote_de_conteudo(self):
        (self.pacote / "textos" / "gancho.py").write_text("print('x')\n", encoding="utf-8")
        self.reprovado("pacote de conteúdo não pode conter código: textos/gancho.py")

    def test_arquivo_malformado_vira_apontamento_e_a_analise_continua(self):
        (self.pacote / "checklists" / "etp.yaml").write_text("rules: [\n", encoding="utf-8")
        (self.pacote / "modelos" / "mapa-riscos.md").write_text("sem front matter\n", encoding="utf-8")
        saida = self.reprovado("checklists/etp.yaml: YAML inválido na linha")
        self.assertIn("modelos/mapa-riscos.md: modelo sem front matter", saida)

    def test_esquema_de_campos_invalido(self):
        (self.pacote / "campos" / "contratacao-tic.schema.json").write_text("{ nao json", encoding="utf-8")
        self.reprovado("campos/contratacao-tic.schema.json: JSON inválido na linha 1")

    def test_chave_obrigatoria_ausente_no_checklist(self):
        self.editar("checklists/etp.yaml", "applies_to_template:", "aplica_se_a:")
        self.reprovado("checklists/etp.yaml: falta a chave obrigatória 'applies_to_template'")


class TestUso(unittest.TestCase):
    def test_argumentos_errados_saem_com_codigo_2(self):
        r = subprocess.run([sys.executable, str(VALIDADOR)], capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 2)
        self.assertIn("uso:", r.stderr)
        self.assertNotIn("Traceback", r.stderr)

    def test_esquema_ilegivel_sai_com_codigo_2(self):
        r = validar(P14133, Path("/caminho/inexistente.json"))
        self.assertEqual(r.returncode, 2)
        self.assertIn("esquema ilegível", r.stderr)
        self.assertNotIn("Traceback", r.stderr)

    def test_pasta_inexistente(self):
        r = validar(Path("/caminho/sem/pacote"))
        self.assertEqual(r.returncode, 1)
        self.assertIn("pasta do pacote não encontrada", r.stdout)


if __name__ == "__main__":
    unittest.main()
