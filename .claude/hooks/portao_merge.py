"""Gancho PreToolUse (Bash): portão de merge e de push do agente (ADR 0041).

Nega:
- push forçado e push para a `main` (inclusive com `git -C <dir>`);
- `gh pr merge` sem `--squash`, com `--admin`, `--merge`, `--rebase` ou `--auto`;
- `gh pr merge` com verificação pendente ou falhando;
- `gh pr merge` que toca caminho do CODEOWNERS sem o "aprovado" do revisor
  registrado num comentário do pull request (marcador abaixo).
Pede confirmação ao revisor ("ask") para mudar regras ou segurança do repositório.

Falha fechado: se não conseguir consultar o pull request, nega.
"""

from __future__ import annotations

import json
import re
import shlex
import sys
from typing import Callable

sys.path.insert(0, __import__("os").path.dirname(__file__))
from _comum import caminho_critico, ler_evento, padroes_codeowners, raiz_projeto, rodar  # noqa: E402

MARCADOR_APROVACAO = "Aprovação do revisor registrada"

_GIT = r"\bgit\b(?:\s+-[Cc]\s+\S+)*\s+push\b"
_SEP = r"[^;&|\n]*"
RE_PUSH_FORCADO = re.compile(_GIT + _SEP + r"(?:\s--force(?:-with-lease)?\b|\s-[a-zA-Z]*f[a-zA-Z]*\b|\s\+\S+)")
RE_PUSH_MAIN = re.compile(_GIT + _SEP + r"\s(?:\S*:)?(?:refs/heads/)?main(?=\s|$|[;&|])")
RE_PUSH = re.compile(_GIT + r"(?P<resto>" + _SEP + r")")
RE_MERGE = re.compile(r"\bgh\s+pr\s+merge\b(?P<resto>" + _SEP + r")")
RE_CONFIG_REPO = re.compile(
    r"\bgh\s+repo\s+edit\b"
    r"|\bgh\s+api\b" + _SEP + r"(?:-X|--method)\s*(?:PUT|PATCH|POST|DELETE)\b" + _SEP +
    r"repos/[^/\s]+/[^/\s]+(?:/(?:rulesets(?:/\S*)?|branches/\S+/protection\S*|actions/permissions\S*|"
    r"private-vulnerability-reporting|vulnerability-alerts|automated-security-fixes|collaborators\S*))?(?=[\s'\"]|$)"
)

Consulta = Callable[[str | None, str | None], dict]

_OPCOES_COM_VALOR = {"--repo", "-R", "--body", "-b", "--body-file", "-F", "--subject", "-t",
                     "--match-head-commit", "--author-email", "-A"}


def _consultar_pr(numero: str | None, repo: str | None = None) -> dict:
    cmd = ["gh", "pr", "view"] + ([numero] if numero else []) + (["--repo", repo] if repo else []) + [
        "--json", "number,baseRefName,files,comments,statusCheckRollup"]
    codigo, saida = rodar(cmd, cwd=raiz_projeto(), timeout=60)
    if codigo != 0:
        raise RuntimeError(saida.strip() or "falha ao consultar o pull request")
    return json.loads(saida)


def _ramo_atual() -> str:
    codigo, saida = rodar(["git", "rev-parse", "--abbrev-ref", "HEAD"], cwd=raiz_projeto(), timeout=30)
    return saida.strip() if codigo == 0 else ""


def _verificacoes_ok(rollup: list[dict]) -> tuple[bool, str]:
    ruins = []
    for c in rollup or []:
        nome = c.get("name") or c.get("context") or "?"
        status = (c.get("status") or "COMPLETED").upper()
        conclusao = (c.get("conclusion") or c.get("state") or "").upper()
        if status != "COMPLETED" or conclusao not in {"SUCCESS", "NEUTRAL", "SKIPPED"}:
            ruins.append(f"{nome} ({status.lower()}/{conclusao.lower() or 'sem resultado'})")
    return (not ruins, ", ".join(ruins))


def avaliar(comando: str, consultar: Consulta = _consultar_pr,
            ramo_atual: Callable[[], str] = _ramo_atual,
            padroes: list[str] | None = None) -> tuple[str, str]:
    """Devolve (decisão, motivo); decisão ∈ {"allow", "deny", "ask"}."""
    if RE_PUSH_FORCADO.search(comando):
        return "deny", "Push forçado é proibido ao agente (ADR 0041)."
    if RE_PUSH_MAIN.search(comando):
        return "deny", "Push para a main é proibido: toda mudança entra por pull request (ADR 0041)."
    m = RE_PUSH.search(comando)
    if m and not m.group("resto").split() and ramo_atual() == "main":
        return "deny", "Push estando na main é proibido: crie um ramo e abra um pull request (ADR 0041)."

    if RE_CONFIG_REPO.search(comando):
        return "ask", ("Mudança em regras ou segurança do repositório: o agente só faz isso "
                       "com pedido explícito do revisor (ADR 0041, item 6).")

    m = RE_MERGE.search(comando)
    if not m:
        return "allow", ""
    try:
        args = shlex.split(m.group("resto"))
    except ValueError:
        return "deny", "Não foi possível interpretar o comando de merge."
    if "--squash" not in args and "-s" not in args:
        return "deny", "Merge só por squash (gh pr merge --squash)."
    proibidos = {"--admin", "--merge", "-m", "--rebase", "-r", "--auto"} & set(args)
    if proibidos:
        return "deny", f"Opção proibida no merge: {', '.join(sorted(proibidos))} (ADR 0041)."
    numero, repo, i = None, None, 0
    while i < len(args):
        a = args[i]
        if a in _OPCOES_COM_VALOR:
            if a in {"--repo", "-R"} and i + 1 < len(args):
                repo = args[i + 1]
            i += 2
            continue
        if a.startswith("--repo="):
            repo = a.split("=", 1)[1]
        elif not a.startswith("-") and numero is None:
            numero = a
        i += 1
    try:
        pr = consultar(numero, repo)
    except Exception as e:  # falha fechado
        return "deny", f"Não foi possível consultar o pull request; merge negado por segurança: {e}"
    if pr.get("baseRefName") != "main":
        return "deny", "O portão de merge só aceita pull request com base na main."
    ok, ruins = _verificacoes_ok(pr.get("statusCheckRollup") or [])
    if not ok:
        return "deny", f"Verificações pendentes ou falhando: {ruins}."
    padroes = padroes if padroes is not None else padroes_codeowners(raiz_projeto())
    criticos = sorted(f["path"] for f in pr.get("files") or [] if caminho_critico(f.get("path", ""), padroes))
    if criticos:
        aprovado = any(MARCADOR_APROVACAO in (c.get("body") or "") for c in pr.get("comments") or [])
        if not aprovado:
            lista = ", ".join(criticos[:10]) + (" ..." if len(criticos) > 10 else "")
            return "deny", ("O pull request toca caminho crítico do CODEOWNERS "
                            f"({lista}) e não tem o \"aprovado\" do revisor registrado. "
                            f"Peça a aprovação ao revisor e registre-a num comentário com "
                            f"\"{MARCADOR_APROVACAO}\" citando o texto dele (ADR 0041).")
    return "allow", ""


def main() -> int:
    evento = ler_evento()
    if evento.get("tool_name") != "Bash":
        return 0
    decisao, motivo = avaliar((evento.get("tool_input") or {}).get("command", ""))
    if decisao == "allow":
        return 0
    print(json.dumps({"hookSpecificOutput": {
        "hookEventName": "PreToolUse",
        "permissionDecision": decisao,
        "permissionDecisionReason": motivo,
    }}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
