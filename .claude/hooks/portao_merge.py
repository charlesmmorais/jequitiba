"""Gancho PreToolUse (Bash): portão de merge, de push e da governança do agente (ADR 0041).

Nega:
- push forçado e push para a `main` (inclusive com `git -C <dir>`);
- `gh pr merge` sem `--squash`, com `--admin`, `--merge`, `--rebase` ou `--auto`;
- `gh pr merge` com verificação pendente ou falhando;
- `gh pr merge` sem as verificações obrigatórias de `.claude/governanca.json` presentes;
- `gh pr merge` de pull request que toca caminho crítico do `.github/CODEOWNERS`, salvo
  quando `.claude/governanca.json` liga a autonomia de merge da fase de construção (adendo
  3 do ADR 0041, até o M10) **e** o pull request tem, para o commit atual, o marcador de
  aprovação de cada subagente revisor exigido (`<!-- revisor-seguranca: aprovado <SHA> -->`;
  em `db/`, também o do `revisor-rls`). Sem a autonomia ligada, vale o adendo 2: o merge
  de caminho crítico é do revisor, pelo GitHub;
- o mesmo pela API REST (`gh api -X PUT repos/<dono>/<repo>/pulls/<n>/merge -f
  merge_method=squash`, a forma que funciona sem GraphQL nas sessões de nuvem), com as
  mesmas regras; auto-merge pela API (`ccr/auto_merge`) sempre negado;
- comando de shell que grave em `.claude/` ou `CLAUDE.md` (sed -i, tee, redirecionamento,
  mv, cp, rm e afins, ou script que abra arquivo para escrita).
Pede confirmação ao revisor ("ask") para mudar regras ou segurança do repositório.

Falha fechado: se não conseguir consultar o pull request, nega.
O gancho lê o texto do comando; ele previne erro, não é barreira contra código ofuscado.
"""

from __future__ import annotations

import json
import os
import re
import shlex
import sys
from pathlib import Path
from typing import Callable

sys.path.insert(0, os.path.dirname(__file__))
from _comum import caminho_critico, ler_evento, padroes_codeowners, raiz_projeto, rodar  # noqa: E402

_GIT = r"\bgit\b(?:\s+-[Cc]\s+\S+)*\s+push\b"
_SEP = r"[^;&|\n]*"
RE_PUSH_FORCADO = re.compile(_GIT + _SEP + r"(?:\s--force(?:-with-lease)?\b|\s-[a-zA-Z]*f[a-zA-Z]*\b|\s\+\S+)")
RE_PUSH_MAIN = re.compile(_GIT + _SEP + r"\s(?:\S*:)?(?:refs/heads/)?main(?=\s|$|[;&|])")
RE_PUSH = re.compile(_GIT + r"(?P<resto>" + _SEP + r")")
RE_MERGE = re.compile(r"\bgh\s+pr\s+merge\b(?P<resto>" + _SEP + r")")
# Merge e auto-merge pela API REST (sessões de nuvem não têm GraphQL).
RE_MERGE_API = re.compile(r"\bgh\s+api\b" + _SEP + r"pulls/[^/\s'\"]+/merge\b" + _SEP)
RE_AUTO_MERGE_API = re.compile(r"\bgh\s+api\b" + _SEP + r"pulls/[^/\s'\"]+/ccr/auto_merge\b")
RE_CONFIG_REPO = re.compile(
    r"\bgh\s+repo\s+edit\b"
    r"|\bgh\s+api\b" + _SEP + r"(?:-X|--method)\s*(?:PUT|PATCH|POST|DELETE)\b" + _SEP +
    r"repos/[^/\s]+/[^/\s]+(?:/(?:rulesets(?:/\S*)?|branches/\S+/protection\S*|actions/permissions\S*|"
    r"private-vulnerability-reporting|vulnerability-alerts|automated-security-fixes|collaborators\S*))?(?=[\s'\"]|$)"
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


GhJson = Callable[[str], object]


def _gh_json(caminho: str) -> object:
    """`gh api <caminho>` (REST) e devolve o JSON. Falha levanta exceção (portão fecha)."""
    codigo, saida = rodar(["gh", "api", caminho], cwd=raiz_projeto(), timeout=60)
    if codigo != 0:
        raise RuntimeError(saida.strip() or f"falha em gh api {caminho}")
    return json.loads(saida)


def _repo_padrao() -> str:
    codigo, saida = rodar(["git", "remote", "get-url", "origin"], cwd=raiz_projeto(), timeout=30)
    m = re.search(r"github\.com[:/]+([^/\s]+)/([^/\s]+?)(?:\.git)?/?$", saida.strip()) if codigo == 0 else None
    if not m:
        raise RuntimeError("não foi possível descobrir o repositório (use --repo dono/nome)")
    return f"{m.group(1)}/{m.group(2)}"


def _consultar_pr(numero: str | None, repo: str | None = None, gh: GhJson = _gh_json,
                  ramo: Callable[[], str] | None = None) -> dict:
    """Consulta o pull request pela API REST (a sessão de nuvem não tem GraphQL, que o
    `gh pr view` usa) e devolve o mesmo formato do `gh pr view --json
    number,baseRefName,files,statusCheckRollup`."""
    repo = repo or _repo_padrao()
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo):
        raise RuntimeError(f"repositório inválido: {repo!r}")
    if numero is None:
        ramo_pr = (ramo or _ramo_atual)()
        dono = repo.split("/")[0]
        abertos = gh(f"repos/{repo}/pulls?state=open&head={dono}:{ramo_pr}")
        if not isinstance(abertos, list) or len(abertos) != 1:
            raise RuntimeError(f"nenhum pull request aberto (ou mais de um) para o ramo {ramo_pr!r}")
        numero = str(abertos[0]["number"])
    numero = numero.rsplit("/", 1)[-1].lstrip("#")
    if not numero.isdigit():
        raise RuntimeError(f"número de pull request inválido: {numero!r}")
    pr = gh(f"repos/{repo}/pulls/{numero}")
    arquivos: list[dict] = []
    for pagina in range(1, 31):  # a API lista no máximo 3000 arquivos
        lote = gh(f"repos/{repo}/pulls/{numero}/files?per_page=100&page={pagina}")
        arquivos += [{"path": f["filename"]} for f in lote]
        if len(lote) < 100:
            break
    else:
        raise RuntimeError("pull request com arquivos demais para conferir")
    sha = pr["head"]["sha"]
    rollup: list[dict] = []
    for pagina in range(1, 11):
        lote = gh(f"repos/{repo}/commits/{sha}/check-runs?per_page=100&page={pagina}")["check_runs"]
        rollup += [{"name": c.get("name"), "status": (c.get("status") or "").upper(),
                    "conclusion": (c.get("conclusion") or "").upper()} for c in lote]
        if len(lote) < 100:
            break
    else:
        raise RuntimeError("verificações demais para conferir")
    for s in gh(f"repos/{repo}/commits/{sha}/status").get("statuses") or []:
        rollup.append({"context": s.get("context"), "state": (s.get("state") or "").upper()})
    comentarios: list[dict] = []
    for pagina in range(1, 31):
        lote = gh(f"repos/{repo}/issues/{numero}/comments?per_page=100&page={pagina}")
        comentarios += [{"body": c.get("body") or ""} for c in lote]
        if len(lote) < 100:
            break
    return {"number": pr["number"], "baseRefName": pr["base"]["ref"], "headRefOid": sha,
            "files": arquivos, "statusCheckRollup": rollup, "comments": comentarios}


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


def _avaliar_governanca(comando: str) -> tuple[str, str] | None:
    if not RE_PROTEGIDO.search(comando):
        return None
    motivo = ("Gravar em .claude/ ou CLAUDE.md pelo shell é proibido: a governança do agente só "
              "muda pelas ferramentas de edição (ADR 0041).")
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
            cwd: Path | None = None,
            gov: dict | None = None) -> tuple[str, str]:
    """Devolve (decisão, motivo); decisão ∈ {"allow", "deny", "ask"}."""
    if RE_PUSH_FORCADO.search(comando):
        return "deny", "Push forçado é proibido ao agente (ADR 0041)."
    if RE_PUSH_MAIN.search(comando):
        return "deny", "Push para a main é proibido: toda mudança entra por pull request (ADR 0041)."
    m = RE_PUSH.search(comando)
    if m and not m.group("resto").split() and ramo_atual() == "main":
        return "deny", "Push estando na main é proibido: crie um ramo e abra um pull request (ADR 0041)."

    regra = _avaliar_governanca(comando)
    if regra:
        return regra

    if RE_CONFIG_REPO.search(comando):
        return "ask", ("Mudança em regras ou segurança do repositório: o agente só faz isso "
                       "com pedido explícito do revisor (ADR 0041).")

    if RE_AUTO_MERGE_API.search(comando):
        return "deny", "Auto-merge é proibido ao agente (ADR 0041)."
    m_api = RE_MERGE_API.search(comando)
    if m_api:
        return _avaliar_merge_api(m_api.group(0), consultar, padroes, gov)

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
    return _avaliar_pr(numero, repo, consultar, padroes, gov)


def _avaliar_merge_api(trecho: str, consultar: Consulta, padroes: list[str] | None,
                       gov: dict | None = None) -> tuple[str, str]:
    """Merge pela API REST (`gh api -X PUT repos/<dono>/<repo>/pulls/<n>/merge -f
    merge_method=squash`), a forma que funciona sem GraphQL. Mesmas regras do
    `gh pr merge`: só squash, verificações verdes e nenhum caminho crítico."""
    try:
        args = shlex.split(trecho)
    except ValueError:
        return "deny", "Não foi possível interpretar o comando de merge."
    alvo, metodo, campos, i = None, None, [], 2
    while i < len(args):
        a = args[i]
        if a in {"-X", "--method"} and i + 1 < len(args):
            metodo = args[i + 1].upper()
            i += 2
            continue
        if a.startswith("--method="):
            metodo = a.split("=", 1)[1].upper()
        elif a in {"-f", "-F", "--field", "--raw-field"} and i + 1 < len(args):
            campos.append(args[i + 1])
            i += 2
            continue
        elif a.startswith(("--field=", "--raw-field=")):
            campos.append(a.split("=", 1)[1])
        elif a.startswith("-"):
            return "deny", f"Opção não aceita no merge pela API: {a} (ADR 0041)."
        elif alvo is None:
            alvo = a
        i += 1
    m = re.fullmatch(r"/?repos/([\w.-]+/[\w.-]+)/pulls/(\d+)/merge", alvo or "")
    if not m:
        return "deny", "Endereço de merge pela API não reconhecido."
    if metodo != "PUT":
        return "deny", "Merge pela API só com -X PUT."
    metodos = [c.split("=", 1)[1] for c in campos if c.startswith("merge_method=")]
    if metodos != ["squash"]:
        return "deny", "Merge só por squash (-f merge_method=squash)."
    return _avaliar_pr(m.group(2), m.group(1), consultar, padroes, gov)


def governanca(raiz: Path | None = None) -> dict:
    """Lê `.claude/governanca.json` (ADR 0041, adendo 3). Ausente ou ilegível: sem
    autonomia para caminho crítico (falha fechado)."""
    arq = (raiz or raiz_projeto()) / ".claude" / "governanca.json"
    try:
        dados = json.loads(arq.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {"autonomia_merge_criticos": False, "checks_obrigatorios": [], "aprovacoes": {}}
    return dados if isinstance(dados, dict) else {"autonomia_merge_criticos": False}


RE_APROVACAO = re.compile(r"<!--\s*(revisor-[a-z]+):\s*aprovado\s+([0-9a-f]{40})\s*-->")


def aprovacoes_do_commit(comentarios: list[dict], sha: str) -> set[str]:
    """Revisores que aprovaram exatamente o commit `sha` (marcador do adendo 3)."""
    feitas = set()
    for c in comentarios or []:
        for revisor, sha_marcado in RE_APROVACAO.findall(c.get("body") or ""):
            if sha and sha_marcado == sha:
                feitas.add(revisor)
    return feitas


def _checks_presentes(rollup: list[dict], obrigatorios: list[str]) -> list[str]:
    nomes = {c.get("name") or c.get("context") for c in rollup or []}
    return [n for n in obrigatorios if n not in nomes]


def _avaliar_pr(numero: str | None, repo: str | None, consultar: Consulta,
                padroes: list[str] | None, gov: dict | None = None) -> tuple[str, str]:
    try:
        pr = consultar(numero, repo)
    except Exception as e:  # falha fechado
        return "deny", f"Não foi possível consultar o pull request; merge negado por segurança: {e}"
    if pr.get("baseRefName") != "main":
        return "deny", "O portão de merge só aceita pull request com base na main."
    gov = gov if gov is not None else governanca()
    faltam = _checks_presentes(pr.get("statusCheckRollup") or [], list(gov.get("checks_obrigatorios") or []))
    if faltam:
        return "deny", f"Verificações obrigatórias que não rodaram neste pull request: {', '.join(faltam)}."
    ok, ruins = _verificacoes_ok(pr.get("statusCheckRollup") or [])
    if not ok:
        return "deny", f"Verificações pendentes ou falhando: {ruins}."
    padroes = padroes if padroes is not None else padroes_codeowners(raiz_projeto())
    criticos = sorted(f["path"] for f in pr.get("files") or [] if caminho_critico(f.get("path", ""), padroes))
    if not criticos:
        return "allow", ""
    lista = ", ".join(criticos[:10]) + (" ..." if len(criticos) > 10 else "")
    if gov.get("autonomia_merge_criticos") is not True:
        return "deny", ("O pull request toca caminho crítico do CODEOWNERS "
                        f"({lista}): o merge é do revisor, pelo GitHub. Avise o revisor "
                        "(adendo 2 do ADR 0041).")
    # Adendo 3 do ADR 0041: caminho crítico só com a aprovação dos subagentes revisores
    # presa ao commit atual do pull request.
    regras = gov.get("aprovacoes") or {}
    exigidas = set(regras.get("todos_criticos") or ["revisor-seguranca"])
    for prefixo, revisores in regras.items():
        if prefixo != "todos_criticos" and any(c.startswith(prefixo) for c in criticos):
            exigidas |= set(revisores)
    sha = pr.get("headRefOid") or ""
    faltando = sorted(exigidas - aprovacoes_do_commit(pr.get("comments") or [], sha))
    if faltando:
        return "deny", ("O pull request toca caminho crítico do CODEOWNERS "
                        f"({lista}): falta a aprovação de {', '.join(faltando)} para o commit "
                        f"{sha or '(desconhecido)'} (adendo 3 do ADR 0041).")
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
