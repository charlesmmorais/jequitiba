"""Funções comuns aos ganchos do agente (ADR 0031, ADR 0041)."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

# No Windows, a saída padrão usa a página de código local; o Claude Code espera UTF-8.
for _fluxo in (sys.stdin, sys.stdout, sys.stderr):
    if hasattr(_fluxo, "reconfigure"):
        _fluxo.reconfigure(encoding="utf-8")


def raiz_projeto() -> Path:
    """Raiz do repositório: CLAUDE_PROJECT_DIR ou dois níveis acima deste arquivo."""
    env = os.environ.get("CLAUDE_PROJECT_DIR")
    return Path(env) if env else Path(__file__).resolve().parents[2]


def ler_evento() -> dict:
    """Lê o JSON que o Claude Code envia na entrada padrão; vazio se não houver."""
    dados = sys.stdin.read()
    return json.loads(dados) if dados.strip() else {}


def rodar(cmd: list[str], cwd: Path | None = None, timeout: int = 900) -> tuple[int, str]:
    """Roda um comando e devolve (código, saída combinada)."""
    try:
        r = subprocess.run(
            cmd,
            cwd=cwd,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
        )
    except FileNotFoundError:
        return 127, f"comando não encontrado: {cmd[0]}"
    except subprocess.TimeoutExpired:
        return 124, f"tempo esgotado ({timeout} s): {' '.join(cmd)}"
    return r.returncode, (r.stdout or "") + (r.stderr or "")


def cauda(texto: str, linhas: int = 60) -> str:
    return "\n".join(texto.strip().splitlines()[-linhas:])


def padroes_codeowners(raiz: Path) -> list[str]:
    """Padrões de caminho de .github/CODEOWNERS (primeira coluna de cada linha útil)."""
    arq = raiz / ".github" / "CODEOWNERS"
    if not arq.exists():
        return []
    padroes = []
    for linha in arq.read_text(encoding="utf-8").splitlines():
        linha = linha.strip()
        if linha and not linha.startswith("#"):
            padroes.append(linha.split()[0])
    return padroes


def caminho_critico(caminho: str, padroes: list[str]) -> bool:
    """True se o caminho (relativo à raiz, com '/') casa com algum padrão do CODEOWNERS.

    Suporta o que o CODEOWNERS do projeto usa: diretório ancorado ('/dir/') e arquivo
    ancorado ('/arquivo'). Padrão não ancorado casa em qualquer profundidade.
    """
    caminho = caminho.replace("\\", "/")
    while caminho.startswith("./"):
        caminho = caminho[2:]
    caminho = caminho.lstrip("/")
    for p in padroes:
        ancorado = p.startswith("/")
        alvo = p.lstrip("/")
        if alvo.endswith("/"):
            if ancorado and caminho.startswith(alvo):
                return True
            if not ancorado and (caminho.startswith(alvo) or f"/{alvo}" in f"/{caminho}"):
                return True
        else:
            if ancorado and caminho == alvo:
                return True
            if not ancorado and (caminho == alvo or caminho.endswith(f"/{alvo}")):
                return True
    return False
