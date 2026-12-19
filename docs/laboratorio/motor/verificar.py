"""Verificação estrutural e cenários de referência. Não substitui o motor Rust."""
from pathlib import Path
from copy import deepcopy
import yaml

class Loader(yaml.SafeLoader):
    def construct_mapping(self, node, deep=False):
        keys = [self.construct_object(k, deep=False) for k, _ in node.value]
        if len(set(keys)) != len(keys):
            raise ValueError("chave duplicada")
        return super().construct_mapping(node, deep)

def check(value, name):
    if not value:
        raise ValueError(name)

def read(text):
    check(len(text.encode()) <= 65536, "tamanho")
    for tok in yaml.scan(text):
        check(not isinstance(tok,(yaml.tokens.TagToken,yaml.tokens.AnchorToken,yaml.tokens.AliasToken)), "token")
    return yaml.load(text,Loader=Loader)

def validate(flows):
    calls = {k:set() for k in flows}
    for name,flow in flows.items():
        check(flow["format"]=="jequitiba.flow/v0.1" and flow["id"]==name, "identidade")
        states=flow["states"]
        edges={k:set() for k in states}
        for k,s in states.items():
            kind=s["type"]
            if kind=="end":
                check(set(s)=={"type"}, "terminal")
                continue
            check(kind in ("task","call") and s["events"], "tipo")
            if kind=="task":
                check(s["role"] and type(s["due_days"]) is int and s["due_days"]>0, "tarefa")
                if "separate_from" in s:
                    check(states[s["separate_from"]]["type"]=="task", "segregação")
            else:
                child=flows[s["flow"]]
                calls[name].add(s["flow"])
                check(s["version"]==child["version"] and s["inputs"]==child["inputs"], "contrato")
                check(set(s["events"])=={i for i,v in child["states"].items() if v["type"]=="end"}, "retornos")
            for e in s["events"].values():
                check(e["to"] in states, "destino")
                edges[k].add(e["to"])
                if "guard" in e:
                    check(e["guard"] in flow.get("rules",{}), "regra")
                if "reason_cites" in e:
                    check(e.get("reason") is True and set(e["reason_cites"]) <= set(e.get("requires",[])), "motivação")
        reached={flow["start"]}
        ends={k for k,s in states.items() if s["type"]=="end"}
        for _ in states:
            reached |= {v for u in reached for v in edges[u]}
            ends |= {u for u,vs in edges.items() if vs & ends}
        check(reached==ends==set(states), "alcance")
    def visit(k,stack):
        check(k not in stack,"recursão")
        for child in calls[k]: visit(child,stack|{k})
    for k in calls: visit(k,set())

def guard(flow,name,facts):
    for clause in flow["rules"][name]["all"]:
        key=clause["field"]
        op,=set(clause)-{"field"}
        x,y=facts.get(key),clause[op]
        if type(x)!=type(y): return False
        if op=="eq" and x!=y: return False
        if op=="gt" and not x>y: return False
        check(op in ("gt","eq"), "operador")
    return True

def cites_ok(event,command,required):
    """Citação estrutural (reason_cites): o comando traz `cites` {tipo: revisão} e cada revisão
    citada tem de ser a exigida em `requires` (`required`: tipo -> revisão vigente).
    Nunca procura a citação no texto da motivação."""
    if "reason_cites" not in event:
        return True
    cites=command.get("cites") or {}
    return all(cites.get(kind) is not None and cites.get(kind)==required.get(kind) for kind in event["reason_cites"])

def walk(flow,events,end):
    state=flow["start"]
    for event in events.split():
        state=flow["states"][state]["events"][event]["to"]
    check(state==end,"percurso")

if __name__=="__main__":
    flows={p.stem:read(p.read_text(encoding="utf-8")) for p in sorted((Path(__file__).parent/"exemplos").glob("*.yaml"))}
    validate(flows)
    c,j,a=(flows[k] for k in ("contratacao","juridico","auditoria"))
    walk(j,"submeter recomendar","ajustar")
    walk(j,"submeter refazer submeter aprovar","favoravel")
    walk(c,"enviar ajustar revisar enviar favoravel autorizar","autorizada")
    walk(c,"enviar contrario negar","encerrada")
    walk(c,"enviar contrario autorizar","autorizada")
    check(c["states"]["decidir_apos_contrario"]["events"]["autorizar"].get("reason_cites")==["parecer"],"parecer citado")
    autorizar=c["states"]["decidir_apos_contrario"]["events"]["autorizar"]
    exigidas={"parecer":"parecer-02","tr":"tr-v2","minuta":"minuta-v2"}
    check(not cites_ok(autorizar,{"reason":"Divirjo do parecer."},exigidas),"sem cites")
    check(not cites_ok(autorizar,{"reason":"x","cites":{"parecer":"parecer-01"}},exigidas),"revisão superada")
    check(not cites_ok(autorizar,{"reason":"Considerei o parecer-02."},exigidas),"citação só no texto")
    check(cites_ok(autorizar,{"reason":"x","cites":{"parecer":"parecer-02"}},exigidas),"citação vigente")
    walk(a,"apontar contestar apontar propor complementar propor verificar aprovar","concluida")
    walk(a,"sem_achados","concluida")
    facts=dict(pesquisa_revisada=True,estimativa_centavos=28800000,pendencias=0)
    check(guard(c,"apto",facts),"apto")
    for patch in ({"pendencias":1},{"estimativa_centavos":0},{"pesquisa_revisada":1}):
        check(not guard(c,"apto",{**facts,**patch}),"bloqueio")
    check(not guard(c,"apto",{}),"ausente")
    check(guard(a,"comprovado",dict(evidencias_validas=1,pendencias=0)),"evidência")
    check(not guard(a,"comprovado",dict(evidencias_validas=0,pendencias=0)),"sem evidência")
    for changed in ("destino","retornos","regra","motivação"):
        bad=deepcopy(flows)
        states=bad["contratacao"]["states"]
        if changed=="retornos": del states["consultar"]["events"]["ajustar"]
        elif changed=="motivação": del states["decidir_apos_contrario"]["events"]["autorizar"]["reason"]
        else: states["preparar"]["events"]["enviar"]["to" if changed=="destino" else "guard"]="inexistente"
        try: validate(bad)
        except ValueError as e: check(str(e)==changed,"erro inesperado")
        else: raise ValueError("falha não detectada")
    print("OK | 3 fluxos | 7 percursos | 7 avaliações de regras | 4 citações | 4 mutações negativas")
