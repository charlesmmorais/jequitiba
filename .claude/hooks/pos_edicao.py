"""Gancho PostToolUse (Edit|Write): verifica o arquivo recém-editado (seção 15, ADR 0031).

- Rust (`*.rs`): `cargo fmt` no workspace e `cargo clippy` no crate do arquivo.
- Migração (`db/migrations/*.sql`): verificador de migrações, quando existir (F05).
- Pacote (`pacotes/**`) ou esquema (`sdk/esquema/**`): validador de pacotes.

Se a verificação falhar, devolve código 2 e o motivo vai ao agente, que precisa corrigir.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(__file__))
from _comum import cauda, ler_evento, raiz_projeto, rodar  # noqa: E402


def _relativo(caminho: str, raiz: Path) -> str | None:
    try:
        return Path(caminho).resolve().relative_to(raiz.resolve()).as_posix()
    except (ValueError, OSError):
        return None


def _crate(arquivo: Path, raiz: Path) -> Path | None:
    """Diretório do Cargo.toml mais próximo, dentro da raiz."""
    for d in arquivo.resolve().parents:
        if (d / "Cargo.toml").exists():
            return d
        if d == raiz.resolve():
            break
    return None


def _pacotes_afetados(rel: str, raiz: Path) -> list[Path]:
    if rel.startswith("sdk/esquema/"):
        return sorted(p.parent for p in (raiz / "pacotes").glob("*/*/pacote.yaml"))
    partes = rel.split("/")
    if partes[0] == "pacotes" and len(partes) >= 3 and (raiz / "pacotes" / partes[1] / partes[2] / "pacote.yaml").exists():
        return [raiz / "pacotes" / partes[1] / partes[2]]
    return []


def verificar(rel: str, raiz: Path) -> list[str]:
    """Devolve a lista de falhas (vazia se tudo passou ou nada se aplica)."""
    falhas: list[str] = []
    if rel.endswith(".rs"):
        crate = _crate(raiz / rel, raiz)
        if crate is None:
            return falhas
        codigo, saida = rodar(["cargo", "fmt", "--all"], cwd=raiz)
        if codigo != 0:
            falhas.append("cargo fmt falhou:\n" + cauda(saida))
        codigo, saida = rodar(["cargo", "clippy", "--all-targets", "--quiet", "--", "-D", "warnings"], cwd=crate)
        if codigo != 0:
            falhas.append(f"cargo clippy falhou em {crate.relative_to(raiz).as_posix() or '.'}:\n" + cauda(saida))
    elif rel.startswith("db/migrations/") and rel.endswith(".sql"):
        verificador = raiz / "db" / "verificar_migracoes.py"
        if verificador.exists():
            codigo, saida = rodar([sys.executable, str(verificador)], cwd=raiz)
            if codigo != 0:
                falhas.append("Verificador de migrações falhou:\n" + cauda(saida))
    else:
        esquema = raiz / "sdk" / "esquema" / "pacote.schema.json"
        validador = raiz / "sdk" / "esquema" / "validar_pacote.py"
        for pacote in _pacotes_afetados(rel, raiz):
            codigo, saida = rodar([sys.executable, str(validador), str(pacote), str(esquema)], cwd=raiz)
            if codigo != 0:
                falhas.append(f"Validador de pacotes falhou em {pacote.relative_to(raiz).as_posix()}:\n" + cauda(saida))
    return falhas


def main() -> int:
    evento = ler_evento()
    caminho = (evento.get("tool_input") or {}).get("file_path")
    if not caminho:
        return 0
    raiz = raiz_projeto()
    rel = _relativo(caminho, raiz)
    if rel is None:
        return 0
    falhas = verificar(rel, raiz)
    if falhas:
        print("\n\n".join(falhas), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
