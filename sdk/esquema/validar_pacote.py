#!/usr/bin/env python3
"""Validador de pacotes de conteúdo do Jequitibá (jequitiba.pacote/v1).

Executa as verificações determinísticas que o catálogo faz na certificação:
manifesto contra o esquema, arquivos listados existentes, esquemas de campos válidos,
variáveis e seções dos modelos coerentes, checklists e roteiros apontando para o que existe,
e ausência de qualquer código executável num pacote de conteúdo.

Uso: python3 validar_pacote.py <pasta-do-pacote> <pacote.schema.json>
Saída: código 0 se aprovado; 1 com a lista de problemas (reprovado); 2 se o uso estiver
errado ou o esquema não puder ser lido.

Diagnóstico (fase L1 do M0-P): nenhum erro do pacote produz traceback. Se o manifesto
falhar no esquema, a análise semântica não roda, e cada erro sai com o caminho do campo
(por exemplo `manifesto: contents/templates/0: ...`). Um arquivo ilegível ou malformado
vira apontamento com o nome do arquivo, e a análise continua nos demais.
"""
import json
import re
import sys
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, FormatChecker
from jsonschema.exceptions import SchemaError

ANCHOR = re.compile(r"\{#([a-z0-9]+)\}")
PLACEHOLDER = re.compile(r"\{\{\s*(?:#if\s+|/if|else)?\s*([a-z_]*)\s*\}\}")
CODE_SUFFIXES = {".wasm", ".js", ".mjs", ".py", ".sh", ".exe", ".so", ".dll"}
# Erros esperados ao ler conteúdo malformado; viram apontamento, nunca traceback.
CONTENT_ERRORS = (OSError, UnicodeDecodeError, ValueError, yaml.YAMLError, KeyError,
                  TypeError, AttributeError, IndexError, SchemaError)


class Problem(ValueError):
    """Problema do pacote, já com mensagem legível."""


def describe(exc: BaseException) -> str:
    """Mensagem curta e legível para um erro de leitura ou de estrutura."""
    if isinstance(exc, Problem):
        return str(exc)
    if isinstance(exc, FileNotFoundError):
        return "arquivo não encontrado"
    if isinstance(exc, UnicodeDecodeError):
        return "arquivo não está em UTF-8"
    if isinstance(exc, yaml.MarkedYAMLError) and exc.problem_mark is not None:
        m = exc.problem_mark
        return f"YAML inválido na linha {m.line + 1}, coluna {m.column + 1}: {exc.problem}"
    if isinstance(exc, yaml.YAMLError):
        return f"YAML inválido: {exc}"
    if isinstance(exc, json.JSONDecodeError):
        return f"JSON inválido na linha {exc.lineno}, coluna {exc.colno}: {exc.msg}"
    if isinstance(exc, SchemaError):
        return f"esquema de campos inválido: {exc.message}"
    if isinstance(exc, KeyError):
        return f"falta a chave obrigatória {exc.args[0]!r}"
    if isinstance(exc, (TypeError, AttributeError, IndexError)):
        return "estrutura inesperada (tipo de valor diferente do formato)"
    return str(exc) or type(exc).__name__


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def read_yaml_mapping(path: Path) -> dict:
    data = yaml.safe_load(read_text(path))
    if not isinstance(data, dict):
        raise Problem("o conteúdo não é um mapeamento YAML (chave: valor)")
    return data


def front_matter(text: str) -> tuple[dict, str]:
    if not text.startswith("---\n"):
        raise Problem("modelo sem front matter")
    parts = text.split("---\n", 2)
    if len(parts) < 3:
        raise Problem("front matter sem a linha de fechamento '---'")
    fm = yaml.safe_load(parts[1])
    if not isinstance(fm, dict):
        raise Problem("front matter não é um mapeamento YAML")
    return fm, parts[2]


def schema_path_of(err) -> str:
    return "/".join(map(str, err.absolute_path)) or "(raiz)"


def check_manifest(root: Path, schema: dict) -> tuple[dict | None, list[str]]:
    """Lê o manifesto e o confere contra o esquema. Devolve o manifesto só se passou."""
    path = root / "pacote.yaml"
    try:
        manifest = read_yaml_mapping(path)
    except CONTENT_ERRORS as e:
        return None, [f"pacote.yaml: {describe(e)}"]
    errors = sorted(Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(manifest),
                    key=lambda e: (schema_path_of(e), e.message))
    problems = [f"manifesto: {schema_path_of(err)}: {err.message}" for err in errors]
    return (None if problems else manifest), problems


def semantic_checks(root: Path, manifest: dict) -> list[str]:
    """Verificações de coerência entre os arquivos do pacote (manifesto já válido)."""
    problems: list[str] = []
    contents: dict = manifest["contents"]
    listed = [p for paths in contents.values() for p in paths]
    for rel in listed:
        if not (root / rel).is_file():
            problems.append(f"arquivo listado e ausente: {rel}")
    # as_posix(): o manifesto usa barras normais, inclusive no Windows
    on_disk = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()} - {"pacote.yaml", "LEIA-ME.md"}
    for extra in sorted(on_disk - set(listed)):
        problems.append(f"arquivo presente e não declarado no manifesto: {extra}")

    if manifest.get("kind") == "content":
        for p in sorted(root.rglob("*")):
            if p.suffix in CODE_SUFFIXES:
                problems.append(f"pacote de conteúdo não pode conter código: {p.relative_to(root).as_posix()}")

    def present(rel: str) -> bool:
        return (root / rel).is_file()

    field_props: set[str] = set()
    for rel in filter(present, contents.get("fields", [])):
        try:
            fschema = json.loads(read_text(root / rel))
            Draft202012Validator.check_schema(fschema)
            field_props |= set(fschema.get("properties", {}))
        except CONTENT_ERRORS as e:
            problems.append(f"{rel}: {describe(e)}")

    params = {p["name"] for p in manifest.get("install_parameters", [])}
    for p in manifest.get("install_parameters", []):
        if p.get("required") and "default" in p:
            problems.append(f"manifesto: parâmetro {p['name']} é obrigatório e tem valor padrão; escolha um dos dois")

    templates: dict[str, dict] = {}
    for rel in filter(present, contents.get("templates", [])):
        try:
            fm, body = front_matter(read_text(root / rel))
            declared = {v["name"] for v in fm.get("variables", [])}
            used = {m for m in PLACEHOLDER.findall(body) if m}
            for name in sorted(used - declared):
                problems.append(f"{rel}: variável usada e não declarada: {name}")
            for v in fm.get("variables", []):
                src = v.get("source", "")
                if src.startswith("package.param."):
                    pname = src.split(".", 2)[2]
                    if pname not in params:
                        problems.append(f"{rel}: variável {v['name']} usa parâmetro de instalação não declarado: {pname}")
                if src.startswith("case.fields."):
                    field = src.split(".")[2]
                    if field not in field_props:
                        problems.append(f"{rel}: variável {v['name']} aponta para campo inexistente: {field}")
            anchors = set(ANCHOR.findall(body))
            sections = {s["id"] for s in fm.get("sections", [])}
            if sections and sections != anchors:
                problems.append(f"{rel}: seções do front matter e âncoras do texto divergem: {sorted(sections ^ anchors)}")
            templates[fm["id"]] = {"sections": anchors, "variables": declared}
        except CONTENT_ERRORS as e:
            problems.append(f"{rel}: {describe(e)}")

    for rel in filter(present, contents.get("checklists", [])):
        try:
            cl = read_yaml_mapping(root / rel)
            tpl = templates.get(cl["applies_to_template"])
            if tpl is None:
                problems.append(f"{rel}: modelo inexistente: {cl['applies_to_template']}")
                continue
            for rule in cl["rules"]:
                secs = rule.get("sections", []) + ([rule["section"]] if "section" in rule else [])
                for s in secs:
                    if s not in tpl["sections"]:
                        problems.append(f"{rel}: regra {rule['id']} cita seção inexistente: {s}")
                if "variable" in rule and rule["variable"] not in tpl["variables"]:
                    problems.append(f"{rel}: regra {rule['id']} cita variável inexistente: {rule['variable']}")
        except CONTENT_ERRORS as e:
            problems.append(f"{rel}: {describe(e)}")

    checklist_paths = set(contents.get("checklists", []))
    for rel in filter(present, contents.get("workflows", [])):
        try:
            wf = read_yaml_mapping(root / rel)
            step_ids = {s["id"] for ph in wf["phases"] for s in ph["steps"]}
            for ph in wf["phases"]:
                for st in ph["steps"]:
                    nxt = st.get("next_on_done")
                    if nxt and nxt not in step_ids:
                        problems.append(f"{rel}: etapa {st['id']} aponta para etapa inexistente: {nxt}")
                    for doc in st.get("expected_documents", []):
                        if doc not in templates:
                            problems.append(f"{rel}: etapa {st['id']} espera modelo inexistente: {doc}")
                    if "checklist" in st and st["checklist"] not in checklist_paths:
                        problems.append(f"{rel}: etapa {st['id']} usa checklist não declarado: {st['checklist']}")
                    for f in st.get("expected_fields", []):
                        if f not in field_props:
                            problems.append(f"{rel}: etapa {st['id']} espera campo inexistente: {f}")
        except CONTENT_ERRORS as e:
            problems.append(f"{rel}: {describe(e)}")

    for rel in filter(present, contents.get("process_types", [])):
        try:
            pt = read_yaml_mapping(root / rel)
            for key in ("fields", "workflow"):
                if pt.get(key) and pt[key] not in listed:
                    problems.append(f"{rel}: {key} aponta para arquivo não declarado: {pt[key]}")
        except CONTENT_ERRORS as e:
            problems.append(f"{rel}: {describe(e)}")
    return problems


def validate(pkg_dir: str, schema: dict) -> tuple[dict | None, list[str]]:
    root = Path(pkg_dir)
    if not root.is_dir():
        return None, [f"pasta do pacote não encontrada: {pkg_dir}"]
    manifest, problems = check_manifest(root, schema)
    if manifest is None:
        # Manifesto reprovado no esquema: a análise semântica não roda.
        return None, problems
    return manifest, semantic_checks(root, manifest)


def main(argv: list[str]) -> int:
    # Saída sempre em UTF-8: no Windows o padrão é a página de código local (cp1252), e
    # quem lê a saída (scripts/check.py, testes, CI) a decodifica como UTF-8.
    for fluxo in (sys.stdout, sys.stderr):
        if hasattr(fluxo, "reconfigure"):
            fluxo.reconfigure(encoding="utf-8")
    if len(argv) != 3:
        print("uso: validar_pacote.py <pasta-do-pacote> <pacote.schema.json>", file=sys.stderr)
        return 2
    try:
        schema = json.loads(Path(argv[2]).read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(schema)
    except (OSError, UnicodeDecodeError, ValueError, SchemaError) as e:
        print(f"ERRO: esquema ilegível ({argv[2]}): {describe(e)}", file=sys.stderr)
        return 2
    try:
        manifest, problems = validate(argv[1], schema)
    except Exception as e:  # noqa: BLE001 — rede de segurança: nunca traceback ao usuário
        print("REPROVADO")
        print(f" - erro interno do validador ({type(e).__name__}: {e}); informe ao mantenedor")
        return 1
    if problems:
        print("REPROVADO")
        for p in problems:
            print(" -", p)
        return 1
    listed = [p for paths in manifest["contents"].values() for p in paths]
    print(f"APROVADO: {manifest['id']} {manifest['version']} — {len(listed)} arquivos verificados")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
