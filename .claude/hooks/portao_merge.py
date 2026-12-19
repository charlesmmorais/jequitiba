"""Gancho PreToolUse (Bash): portão de merge, de push e da governança do agente (ADR 0041).

Nega:
- push forçado e push para a `main` (inclusive com `git -C <dir>`);
- `gh pr merge` sem `--squash`, com `--admin`, `--merge`, `--rebase` ou `--auto`;
- `gh pr merge` com verificação pendente ou falhando;
- `gh pr merge` que toca caminho do CODEOWNERS sem o "aprovado" do revisor preso ao
  commit atual: comentário "Aprovação do revisor registrada: <SHA>", em que <SHA> é o
  `headRefOid` do pull request. Commit novo invalida a aprovação;
- comando que poste ou edite comentário ou revisão contendo o marcador de aprovação
  (gh pr/issue comment, gh pr review, gh pr/issue edit, gh api, curl), inclusive com o
  texto vindo de arquivo (--body-file, -F, --input, campo=@arquivo) ou da entrada padrão;
- comando de shell que grave em `.claude/` ou `CLAUDE.md` (sed -i, tee, redirecionamento,
  mv, cp, rm e afins, ou script que abra arquivo para escrita).
Pede confirmação ao revisor ("ask") para mudar regras ou segurança do repositório.

Falha fechado: se não conseguir consultar o pull request ou ler o arquivo do corpo, nega.
O gancho lê o texto do comando; não é uma barreira contra código deliberadamente ofuscado
(risco residual registrado no ADR 0041).
"""

from __future__ import annotations

import json
import os
import re
import shlex
import sys
import unicodedata
from pathlib import Path
from typing import Callable

sys.path.insert(0, os.path.dirname(__file__))
from _comum import caminho_critico, ler_evento, padroes_codeowners, raiz_projeto, rodar  # noqa: E402

MARCADOR_APROVACAO = "Aprovação do revisor registrada"
RE_APROVACAO = re.compile(re.escape(MARCADOR_APROVACAO) + r":\s*([0-9a-fA-F]{40})\b")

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

# Comandos que postam ou editam comentário, revisão ou corpo de pull request/issue.
RE_POSTAGEM = re.compile(
    r"\bgh\s+(?:pr\s+(?:comment|review|edit)|issue\s+(?:comment|edit))\b"
    r"|\bgh\s+api\b[^\n]*(?:/(?:issues|pulls)\b|\bgraphql\b)"
    r"|\bcurl\b[^\n]*api\.github\.com"
)

# Governança do agente: `.claude/` e `CLAUDE.md`.
_PROTEGIDO = r"(?:\.claude(?:[/\\]|\b)|CLAUDE\.md\b)"
RE_PROTEGIDO = re.compile(_PROTEGIDO)
RE_REDIRECIONA_PROTEGIDO = re.compile(r">>?\s*['\"]?[^\s'\";&|]*" + _PROTEGIDO)
RE_VERBO_SHELL = re.compile(
    r"\b(?:sed|perl)\b[^\n]*\s-[a-zA-Z]*i"
    r"|\b(?:tee|mv|cp|rm|rmdir|install|truncate|ln|chmod|chown|dd|touch|mkdir|rsync|unzip|tar)\b"
    r"|\bgit\s+(?:checkout|restore|rm|mv|clean|reset|stash|apply|am)\b"
)
RE_INTERPRETADOR = re.compile(r"\b(?:python3?|py|node|ruby|perl|pwsh|powershell)\b|<<")
RE_ESCRITA_SCRIPT = re.compile(
    r"open\([^)]*['\"][wax]|open\([^)]*['\"]r\+|write_(?:text|bytes)\(|\.unlink\(|\.rename\(|\.replace\("
    r"|os\.(?:remove|rename|replace|unlink)\(|shutil\.|writeFile|Set-Content|Out-File|Remove-Item|Move-Item|Copy-Item"
)

Consulta = Callable[[str | None, str | None], dict]

_OPCOES_COM_VALOR = {"--repo", "-R", "--body", "-b", "--body-file", "-F", "--subject", "-t",
                     "--match-head-commit", "--author-email", "-A"}


def _sem_acento(texto: str) -> str:
    return "".join(c for c in unicodedata.normalize("NFKD", texto) if not unicodedata.combining(c)).lower()


_MARCADOR_NORMAL = _sem_acento(MARCADOR_APROVACAO)


def contem_marcador(texto: str) -> bool:
    """Marcador de aprovação no texto, sem diferenciar acento nem caixa."""
    return _MARCADOR_NORMAL in _sem_acento(texto)


def _consultar_pr(numero: str | None, repo: str | None = None) -> dict:
    cmd = ["gh", "pr", "view"] + ([numero] if numero else []) + (["--repo", repo] if repo else []) + [
        "--json", "number,baseRefName,headRefOid,files,comments,statusCheckRollup"]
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


def aprovacao_vale(comentarios: list[dict], head_sha: str) -> bool:
    """True se algum comentário traz o marcador com o SHA do commit atual do pull request."""
    head = (head_sha or "").lower()
    if len(head) != 40:
        return False
    return any(m.group(1).lower() == head
               for c in comentarios or [] for m in RE_APROVACAO.finditer(c.get("body") or ""))


def _arquivos_do_corpo(comando: str) -> list[str]:
    """Arquivos de onde o comando de postagem lê texto; '-' significa entrada padrão."""
    try:
        tokens = shlex.split(comando, posix=True)
    except ValueError:
        return ["-"]
    arquivos = []
    for i, t in enumerate(tokens):
        if t in {"--body-file", "-F", "--input", "--field", "-f", "--raw-field"} and i + 1 < len(tokens):
            valor = tokens[i + 1]
            if t in {"--body-file", "--input"} or (t == "-F" and "=" not in valor):
                arquivos.append(valor)
            elif "=@" in valor:
                arquivos.append(valor.split("=@", 1)[1])
        elif t.startswith(("--body-file=", "--input=")):
            arquivos.append(t.split("=", 1)[1])
        elif "=@" in t:
            arquivos.append(t.split("=@", 1)[1])
    return arquivos


def _avaliar_postagem(comando: str, cwd: Path) -> tuple[str, str] | None:
    if not RE_POSTAGEM.search(comando):
        return None
    if contem_marcador(comando):
        return "deny", ("O agente não posta nem edita o marcador de aprovação: só o revisor "
                        "registra o \"aprovado\" (ADR 0041).")
    for arq in _arquivos_do_corpo(comando):
        if arq == "-":
            return "deny", ("Postagem com texto vindo da entrada padrão não pode ser inspecionada; "
                            "use --body ou --body-file com arquivo (ADR 0041).")
        caminho = Path(arq) if Path(arq).is_absolute() else cwd / arq
        try:
            conteudo = caminho.read_text(encoding="utf-8", errors="replace")
        except OSError:
            return "deny", f"Não foi possível ler o arquivo do corpo da postagem ({arq}); negado por segurança."
        if contem_marcador(conteudo):
            return "deny", ("O arquivo do corpo contém o marcador de aprovação: só o revisor registra o "
                            "\"aprovado\" (ADR 0041).")
    return None


def _avaliar_governanca(comando: str) -> tuple[str, str] | None:
    if not RE_PROTEGIDO.search(comando):
        return None
    motivo = ("Gravar em .claude/ ou CLAUDE.md pelo shell é proibido: a governança do agente só "
              "muda pelas ferramentas de edição, com confirmação do revisor (ADR 0041).")
    if RE_REDIRECIONA_PROTEGIDO.search(comando):
        return "deny", motivo
    for segmento in re.split(r"&&|\|\||[;|\n]", comando):
        if RE_PROTEGIDO.search(segmento) and RE_VERBO_SHELL.search(segmento):
            return "deny", motivo
    if RE_INTERPRETADOR.search(comando) and RE_ESCRITA_SCRIPT.search(comando):
        return "deny", motivo
    return None


def avaliar(comando: str, consultar: Consulta = _consultar_pr,
            ramo_atual: Callable[[], str] = _ramo_atual,
            padroes: list[str] | None = None,
            cwd: Path | None = None) -> tuple[str, str]:
    """Devolve (decisão, motivo); decisão ∈ {"allow", "deny", "ask"}."""
    cwd = cwd or raiz_projeto()
    if RE_PUSH_FORCADO.search(comando):
        return "deny", "Push forçado é proibido ao agente (ADR 0041)."
    if RE_PUSH_MAIN.search(comando):
        return "deny", "Push para a main é proibido: toda mudança entra por pull request (ADR 0041)."
    m = RE_PUSH.search(comando)
    if m and not m.group("resto").split() and ramo_atual() == "main":
        return "deny", "Push estando na main é proibido: crie um ramo e abra um pull request (ADR 0041)."

    for regra in (_avaliar_governanca(comando), _avaliar_postagem(comando, cwd)):
        if regra:
            return regra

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
    if criticos and not aprovacao_vale(pr.get("comments") or [], pr.get("headRefOid") or ""):
        lista = ", ".join(criticos[:10]) + (" ..." if len(criticos) > 10 else "")
        head = pr.get("headRefOid") or "?"
        return "deny", ("O pull request toca caminho crítico do CODEOWNERS "
                        f"({lista}) e não tem o \"aprovado\" do revisor para o commit atual. "
                        f"O revisor registra num comentário: \"{MARCADOR_APROVACAO}: {head}\". "
                        "Commit novo invalida a aprovação anterior (ADR 0041).")
    return "allow", ""


def main() -> int:
    evento = ler_evento()
    if evento.get("tool_name") != "Bash":
        return 0
    cwd = Path(evento["cwd"]) if evento.get("cwd") else None
    decisao, motivo = avaliar((evento.get("tool_input") or {}).get("command", ""), cwd=cwd)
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
