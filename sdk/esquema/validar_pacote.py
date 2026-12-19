#!/usr/bin/env python3
"""Validador de pacotes de conteúdo do Jequitibá (jequitiba.pacote/v1).

Executa as verificações determinísticas que o catálogo faz na certificação:
manifesto contra o esquema, arquivos listados existentes, esquemas de campos válidos,
variáveis e seções dos modelos coerentes, checklists e roteiros apontando para o que existe,
e ausência de qualquer código executável num pacote de conteúdo.

Uso: python3 validar_pacote.py <pasta-do-pacote> <pacote.schema.json>
Saída: código 0 se aprovado; 1 com a lista de problemas.
"""
import json
import re
import sys
from pathlib import Path

import yaml
from jsonschema import Draft202012Validator, FormatChecker

ANCHOR = re.compile(r"\{#([a-z0-9]+)\}")
PLACEHOLDER = re.compile(r"\{\{\s*(?:#if\s+|/if|else)?\s*([a-z_]*)\s*\}\}")
CODE_SUFFIXES = {".wasm", ".js", ".mjs", ".py", ".sh", ".exe", ".so", ".dll"}


def front_matter(text: str) -> tuple[dict, str]:
    if not text.startswith("---\n"):
        raise ValueError("modelo sem front matter")
    _, fm, body = text.split("---\n", 2)
    return yaml.safe_load(fm), body


def main(pkg_dir: str, schema_path: str) -> int:
    root = Path(pkg_dir)
    problems: list[str] = []
    manifest = yaml.safe_load((root / "pacote.yaml").read_text(encoding="utf-8"))

    schema = json.loads(Path(schema_path).read_text(encoding="utf-8"))
    for err in Draft202012Validator(schema, format_checker=FormatChecker()).iter_errors(manifest):
        problems.append(f"manifesto: {'/'.join(map(str, err.path)) or '(raiz)'}: {err.message}")

    listed = [p for paths in manifest.get("contents", {}).values() for p in paths]
    for rel in listed:
        if not (root / rel).is_file():
            problems.append(f"arquivo listado e ausente: {rel}")
    # as_posix(): o manifesto usa barras normais, inclusive no Windows
    on_disk = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()} - {"pacote.yaml", "LEIA-ME.md"}
    for extra in sorted(on_disk - set(listed)):
        problems.append(f"arquivo presente e não declarado no manifesto: {extra}")

    if manifest.get("kind") == "content":
        for p in root.rglob("*"):
            if p.suffix in CODE_SUFFIXES:
                problems.append(f"pacote de conteúdo não pode conter código: {p.relative_to(root).as_posix()}")

    field_props: set[str] = set()
    for rel in manifest["contents"].get("fields", []):
        fschema = json.loads((root / rel).read_text(encoding="utf-8"))
        Draft202012Validator.check_schema(fschema)
        field_props |= set(fschema.get("properties", {}))

    params = {p["name"] for p in manifest.get("install_parameters", [])}
    for p in manifest.get("install_parameters", []):
        if p.get("required") and "default" in p:
            problems.append(f"manifesto: parâmetro {p['name']} é obrigatório e tem valor padrão; escolha um dos dois")
    templates: dict[str, dict] = {}
    for rel in manifest["contents"].get("templates", []):
        fm, body = front_matter((root / rel).read_text(encoding="utf-8"))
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

    for rel in manifest["contents"].get("checklists", []):
        cl = yaml.safe_load((root / rel).read_text(encoding="utf-8"))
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

    checklist_paths = set(manifest["contents"].get("checklists", []))
    for rel in manifest["contents"].get("workflows", []):
        wf = yaml.safe_load((root / rel).read_text(encoding="utf-8"))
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

    for rel in manifest["contents"].get("process_types", []):
        pt = yaml.safe_load((root / rel).read_text(encoding="utf-8"))
        for key in ("fields", "workflow"):
            if pt.get(key) and pt[key] not in listed:
                problems.append(f"{rel}: {key} aponta para arquivo não declarado: {pt[key]}")

    if problems:
        print("REPROVADO")
        for p in problems:
            print(" -", p)
        return 1
    print(f"APROVADO: {manifest['id']} {manifest['version']} — {len(listed)} arquivos verificados")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
