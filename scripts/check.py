"""Verificação rápida do repositório: o mesmo conjunto de `make check` e da pipeline.

Uso: python scripts/check.py

Na F01, cobre o que já existe no repositório:
- configuração do agente (settings.json, .mcp.json, subagentes e skills);
- validador de pacotes sobre todos os pacotes em pacotes/ e testes do validador;
- testes dos ganchos do agente (tests/hooks).
As fatias seguintes acrescentam verificações aqui (Rust, migrações, Cedar, isolamento).
Código de saída 0 se tudo passou; 1 se alguma verificação falhou.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[1]


def _frontmatter(arq: Path) -> dict[str, str]:
    texto = arq.read_text(encoding="utf-8")
    if not texto.startswith("---\n"):
        return {}
    bloco = texto.split("---\n", 2)[1]
    campos = {}
    for linha in bloco.splitlines():
        if ":" in linha and not linha.startswith(" "):
            k, v = linha.split(":", 1)
            campos[k.strip()] = v.strip()
    return campos


def checar_config_agente() -> list[str]:
    erros = []
    for nome in [".claude/settings.json", ".mcp.json"]:
        arq = RAIZ / nome
        try:
            json.loads(arq.read_text(encoding="utf-8"))
        except (OSError, ValueError) as e:
            erros.append(f"{nome}: JSON inválido ou ausente ({e})")
    for arq in sorted((RAIZ / ".claude" / "agents").glob("*.md")):
        fm = _frontmatter(arq)
        for campo in ("name", "description"):
            if not fm.get(campo):
                erros.append(f"{arq.relative_to(RAIZ).as_posix()}: falta '{campo}' no frontmatter")
        if fm.get("name") and fm["name"] != arq.stem:
            erros.append(f"{arq.relative_to(RAIZ).as_posix()}: 'name' difere do nome do arquivo")
    for arq in sorted((RAIZ / ".claude" / "skills").glob("*/SKILL.md")):
        fm = _frontmatter(arq)
        if not fm.get("description"):
            erros.append(f"{arq.relative_to(RAIZ).as_posix()}: falta 'description' no frontmatter")
    if not (RAIZ / ".github" / "CODEOWNERS").exists():
        erros.append(".github/CODEOWNERS ausente")
    return erros


def checar_pacotes() -> list[str]:
    erros = []
    esquema = RAIZ / "sdk" / "esquema" / "pacote.schema.json"
    validador = RAIZ / "sdk" / "esquema" / "validar_pacote.py"
    for manifesto in sorted((RAIZ / "pacotes").glob("*/*/pacote.yaml")):
        r = subprocess.run([sys.executable, str(validador), str(manifesto.parent), str(esquema)],
                           capture_output=True, text=True, encoding="utf-8", errors="replace")
        if r.returncode != 0:
            erros.append(f"{manifesto.parent.relative_to(RAIZ).as_posix()}:\n{r.stdout}{r.stderr}".rstrip())
    # Testes do próprio validador (fase L1 do M0-P; AC01).
    r = subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "sdk/esquema/testes"],
                       cwd=RAIZ, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode != 0:
        erros.append(f"testes do validador falharam:\n{r.stdout}{r.stderr}".rstrip())
    return erros


def checar_testes_ganchos() -> list[str]:
    r = subprocess.run([sys.executable, "-m", "unittest", "discover", "-s", "tests/hooks"],
                       cwd=RAIZ, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return [] if r.returncode == 0 else [f"testes dos ganchos falharam:\n{r.stdout}{r.stderr}".rstrip()]


def main() -> int:
    etapas = [
        ("configuração do agente", checar_config_agente),
        ("pacotes", checar_pacotes),
        ("testes dos ganchos", checar_testes_ganchos),
    ]
    falhou = False
    for nome, etapa in etapas:
        erros = etapa()
        print(f"[{'ok' if not erros else 'FALHOU'}] {nome}")
        for e in erros:
            print("  " + e.replace("\n", "\n  "))
        falhou = falhou or bool(erros)
    return 1 if falhou else 0


if __name__ == "__main__":
    sys.exit(main())
