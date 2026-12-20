"""Verificação rápida do repositório: o mesmo conjunto de `make check` e da pipeline.

Uso: python scripts/check.py

Uso: python scripts/check.py [--etapas nome1,nome2]   (padrão: todas)

Etapas:
- agente: configuração do agente (settings.json, .mcp.json, subagentes e skills);
- pacotes: validador de pacotes sobre todos os pacotes em pacotes/ e testes do validador;
- ganchos: testes dos ganchos do agente (tests/hooks);
- rust (F02): cargo fmt, clippy (pedantic como erro), testes (inclusive os de
  arquitetura), cargo deny e cargo audit;
- web (F02): typecheck, eslint e build de apps/web;
- migracoes (F05): verificador de migrações por catálogo (PostgreSQL 18.7 em Docker)
  e os testes dele. Os testes Rust de integração (isolamento) também usam Docker.
As fatias seguintes acrescentam verificações aqui (Cedar, auditoria).
Ferramenta ausente é falha, nunca etapa pulada. Para limitar a memória da
compilação, use CARGO_BUILD_JOBS (risco R12 do M0).
Código de saída 0 se tudo passou; 1 se alguma verificação falhou.
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[1]

# No Windows a saída padrão usa a página de código local; as mensagens têm acentos.
for _fluxo in (sys.stdout, sys.stderr):
    if hasattr(_fluxo, "reconfigure"):
        _fluxo.reconfigure(encoding="utf-8")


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


# Versões fixadas das ferramentas Rust de verificação (V-56 e V-57).
FERRAMENTAS_CARGO = {"cargo-deny": "0.22.3", "cargo-audit": "0.23.0"}


def _rodar(cmd: list[str], cwd: Path, rotulo: str) -> list[str]:
    try:
        r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    except FileNotFoundError:
        return [f"{rotulo}: comando não encontrado ({cmd[0]})"]
    if r.returncode == 0:
        return []
    saida = (r.stdout + r.stderr).strip().splitlines()
    return [f"{rotulo} falhou:\n" + "\n".join(saida[-60:])]


def _versao_cargo_sub(nome: str) -> str | None:
    try:
        r = subprocess.run(["cargo", nome.removeprefix("cargo-"), "--version"], cwd=RAIZ,
                           capture_output=True, text=True, encoding="utf-8", errors="replace")
    except FileNotFoundError:
        return None
    if r.returncode != 0:
        return None
    partes = r.stdout.split()
    return partes[1] if len(partes) > 1 else None


def checar_rust() -> list[str]:
    if not (RAIZ / "Cargo.toml").exists():
        return ["Cargo.toml ausente na raiz: o workspace Rust existe desde a F02"]
    if shutil.which("cargo") is None:
        return ["cargo ausente: instale o rustup (o rust-toolchain.toml fixa a versão)"]
    erros = []
    for nome, versao in FERRAMENTAS_CARGO.items():
        achada = _versao_cargo_sub(nome)
        if achada != versao:
            erros.append(f"{nome} {versao} ausente (achada: {achada or 'nenhuma'}); "
                         f"instale com: cargo install --locked {nome}@{versao}")
    if erros:
        return erros
    passos = [
        (["cargo", "fmt", "--all", "--check"], "cargo fmt"),
        (["cargo", "clippy", "--workspace", "--all-targets", "--all-features", "--locked", "--", "-D", "warnings"],
         "cargo clippy"),
        (["cargo", "test", "--workspace", "--all-features", "--locked"], "cargo test"),
        (["cargo", "deny", "--locked", "check"], "cargo deny"),
        (["cargo", "audit", "--deny", "warnings"], "cargo audit"),
    ]
    for cmd, rotulo in passos:
        erros += _rodar(cmd, RAIZ, rotulo)
    erros += checar_excecoes_audit()
    return erros


# Exceções de .cargo/audit.toml: crate que só pode estar no Cargo.lock, nunca compilado (P-41).
NAO_COMPILADOS = {"RUSTSEC-2026-0543": "chrono"}


def checar_excecoes_audit() -> list[str]:
    erros = []
    for aviso, crate in NAO_COMPILADOS.items():
        r = subprocess.run(["cargo", "tree", "--locked", "--workspace", "--all-features", "--target", "all",
                            "-e", "all", "-i", crate], cwd=RAIZ, capture_output=True, text=True,
                           encoding="utf-8", errors="replace")
        if r.returncode != 0:
            erros.append(f"cargo tree falhou ao conferir a exceção {aviso}: {r.stderr.strip()[-300:]}")
        elif r.stdout.strip():
            erros.append(f"{crate} passou a ser compilado: a exceção {aviso} de .cargo/audit.toml "
                         f"deixou de valer (P-41)")
    return erros


def checar_web() -> list[str]:
    web = RAIZ / "apps" / "web"
    if not (web / "package.json").exists():
        return ["apps/web/package.json ausente: o app web existe desde a F02"]
    npm = shutil.which("npm")
    if npm is None:
        return ["npm ausente: instale o Node.js 22.13 ou mais novo"]
    erros = []
    # Reinstala quando o lockfile muda. `--ignore-scripts`: nenhum script de instalação
    # de dependência roda na sessão nem na CI.
    marca = web / "node_modules" / ".package-lock.json"
    lock = web / "package-lock.json"
    if not marca.exists() or marca.stat().st_mtime < lock.stat().st_mtime:
        erros += _rodar([npm, "ci", "--ignore-scripts", "--no-audit", "--no-fund"], web, "npm ci")
        if erros:
            return erros
    for script in ("typecheck", "lint", "build"):
        erros += _rodar([npm, "run", script], web, f"npm run {script}")
    return erros


def checar_migracoes() -> list[str]:
    if not (RAIZ / "db" / "migrations").is_dir():
        return ["db/migrations ausente: as migrações existem desde a F05"]
    erros = _rodar([sys.executable, "db/verificar_migracoes.py"], RAIZ, "verificador de migrações")
    erros += _rodar([sys.executable, "-m", "unittest", "discover", "-s", "db/testes"], RAIZ,
                    "testes do verificador de migrações")
    return erros


def main() -> int:
    todas = {
        "agente": ("configuração do agente", checar_config_agente),
        "pacotes": ("pacotes", checar_pacotes),
        "ganchos": ("testes dos ganchos", checar_testes_ganchos),
        "rust": ("Rust (fmt, clippy, testes, deny, audit)", checar_rust),
        "web": ("web (typecheck, eslint, build)", checar_web),
        "migracoes": ("migrações (verificador por catálogo e testes)", checar_migracoes),
    }
    parser = argparse.ArgumentParser(description="Verificação rápida do Jequitibá.")
    parser.add_argument("--etapas", default=",".join(todas),
                        help=f"etapas separadas por vírgula (padrão: {','.join(todas)})")
    pedidas = [e.strip() for e in parser.parse_args().etapas.split(",") if e.strip()]
    desconhecidas = [e for e in pedidas if e not in todas]
    if desconhecidas or not pedidas:
        parser.error(f"etapas desconhecidas: {desconhecidas}; válidas: {list(todas)}")
    falhou = False
    for nome, etapa in (todas[e] for e in pedidas):
        erros = etapa()
        print(f"[{'ok' if not erros else 'FALHOU'}] {nome}")
        for e in erros:
            print("  " + e.replace("\n", "\n  "))
        falhou = falhou or bool(erros)
    return 1 if falhou else 0


if __name__ == "__main__":
    sys.exit(main())
