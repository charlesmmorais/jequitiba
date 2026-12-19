"""Gancho Stop: o agente não encerra a tarefa com a verificação falhando (seção 15, critério C5).

Se houver mudança no ramo (arquivos alterados ou commits à frente de origin/main),
roda `scripts/check.py`, o mesmo conjunto rápido do `make check` (a partir da F02 o
`Makefile` chama este script). Se falhar, devolve código 2: o Claude Code não deixa
o agente parar e mostra o motivo.
"""

from __future__ import annotations

import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
from _comum import cauda, ler_evento, raiz_projeto, rodar  # noqa: E402


def ha_mudanca(raiz) -> bool:
    codigo, saida = rodar(["git", "status", "--porcelain"], cwd=raiz, timeout=60)
    if codigo != 0 or saida.strip():
        return True
    codigo, saida = rodar(["git", "rev-list", "--count", "origin/main..HEAD"], cwd=raiz, timeout=60)
    return codigo != 0 or saida.strip() not in {"", "0"}


def main() -> int:
    # Também roda quando `stop_hook_active` é verdadeiro: a continuação forçada por este
    # gancho só termina com a verificação verde. O Claude Code limita as continuações
    # seguidas (8 por padrão), o que impede laço infinito.
    ler_evento()
    raiz = raiz_projeto()
    if not ha_mudanca(raiz):
        return 0
    codigo, saida = rodar([sys.executable, str(raiz / "scripts" / "check.py")], cwd=raiz, timeout=1800)
    if codigo != 0:
        print("A verificação (scripts/check.py, o mesmo de `make check`) falhou. "
              "Corrija antes de encerrar a tarefa:\n" + cauda(saida, 80), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
