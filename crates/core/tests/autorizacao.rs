//! Testes das políticas Cedar de `policies/` (ADR 0006; seção 11; F07 do M0).
//!
//! Entidades sintéticas com o esquema real: `Case` e `Document` só nascem no M2 (R8).
//! Cobertura exigida pela skill `nova-politica-cedar`: casos permitidos e negados por
//! regra, cada ação A3 negada para `ai`, `mcp` e `extension`, leitura entre órgãos sem
//! grant, com grant vencido ou revogado (fora de `activeGrantees`) e papéis conflitantes.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use jequitiba_core::platform::port::{
    ActingVia, Authorizer, AuthzError, Decision, Denial, DenialSink, Id128, PersonId,
    RequestContext, Resource, ResourceKind, TenantId,
};
use serde_json::{Value, json};

const ORGAO_A: &str = "01940000-0000-7000-8000-00000000000a";
const ORGAO_B: &str = "01940000-0000-7000-8000-00000000000b";
/// Pessoa de A lotada na unidade dona do processo.
const ANA: &str = "01940000-0000-7000-8000-0000000000a1";
/// Pessoa de A em outra unidade, sem participação.
const CAIO: &str = "01940000-0000-7000-8000-0000000000a2";
/// Pessoa de B.
const BRUNO: &str = "01940000-0000-7000-8000-0000000000b1";
const PROCESSO: &str = "01940000-0000-7000-8000-00000000c001";
const DOCUMENTO: &str = "01940000-0000-7000-8000-00000000d001";

const A3: [&str; 8] = [
    "signature.sign",
    "summons.acknowledge",
    "disposition.approve",
    "disposition.execute",
    "access_level.downgrade",
    "security_classification.modify",
    "permission.modify",
    "ai_proposal.approve",
];

fn politicas() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies")
}

fn autorizador() -> Authorizer {
    Authorizer::from_dir(&politicas()).expect("políticas e esquema válidos")
}

/// Políticas reais mais uma que permite tudo: prova que os `forbid` vencem qualquer `permit`.
fn autorizador_com_permite_tudo() -> (Authorizer, tempfile_dir::Dir) {
    let dir = tempfile_dir::Dir::new();
    for e in std::fs::read_dir(politicas()).expect("policies/") {
        let p = e.expect("entrada").path();
        std::fs::copy(&p, dir.path().join(p.file_name().expect("nome"))).expect("cópia");
    }
    std::fs::write(
        dir.path().join("zz_teste_permite_tudo.cedar"),
        "@id(\"teste_permite_tudo\")\npermit (principal, action, resource);\n",
    )
    .expect("política de teste");
    (Authorizer::from_dir(dir.path()).expect("carga"), dir)
}

/// Diretório temporário só com a biblioteca padrão.
mod tempfile_dir {
    use std::path::{Path, PathBuf};

    pub struct Dir(PathBuf);

    impl Dir {
        pub fn new() -> Self {
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("relógio")
                .as_nanos();
            let p =
                std::env::temp_dir().join(format!("jequitiba-cedar-{}-{n}", std::process::id()));
            std::fs::create_dir_all(&p).expect("diretório temporário");
            Self(p)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[derive(Default)]
struct Registro(RefCell<Vec<Denial>>);

impl DenialSink for Registro {
    fn record(&self, denial: Denial) {
        self.0.borrow_mut().push(denial);
    }
}

fn e(tipo: &str, id: &str) -> Value {
    json!({ "__entity": { "type": tipo, "id": id } })
}

fn p(tipo: &str, id: &str) -> Value {
    json!({ "type": tipo, "id": id })
}

struct Cenario {
    acesso: &'static str,
    grau: &'static str,
    participantes: Vec<&'static str>,
    credenciais: Vec<&'static str>,
    /// Destinatários vigentes (pessoa ou órgão). Grant vencido ou revogado não entra
    /// aqui: o carregador de entidades o filtra (seção 11).
    grantees: Vec<(&'static str, &'static str)>,
    conflito: Vec<&'static str>,
}

impl Default for Cenario {
    fn default() -> Self {
        Self {
            acesso: "public",
            grau: "unclassified",
            participantes: vec![],
            credenciais: vec![],
            grantees: vec![],
            conflito: vec![],
        }
    }
}

fn entidades(c: &Cenario) -> String {
    let pessoa = |id: &str, tenant: &str, unidade: &str| {
        let mut pais = vec![p("OrgUnit", unidade), p("Tenant", tenant)];
        if c.participantes.contains(&id) {
            pais.push(p("Group", "participantes"));
        }
        if c.credenciais.contains(&id) {
            pais.push(p("Group", "credenciais"));
        }
        if c.grantees.contains(&("Person", id)) {
            pais.push(p("Group", "grantees"));
        }
        json!({
            "uid": p("Person", id),
            "attrs": {
                "tenant": e("Tenant", tenant),
                "units": [e("OrgUnit", unidade)],
                "hasConflictingRoles": c.conflito.contains(&id),
            },
            "parents": pais,
        })
    };
    let tenant = |id: &str| {
        let pais: Vec<Value> = if c.grantees.contains(&("Tenant", id)) {
            vec![p("Group", "grantees")]
        } else {
            vec![]
        };
        json!({ "uid": p("Tenant", id), "attrs": {}, "parents": pais })
    };
    let unidade = |id: &str, t: &str| json!({ "uid": p("OrgUnit", id), "attrs": {}, "parents": [p("Tenant", t)] });
    let grupo = |id: &str| json!({ "uid": p("Group", id), "attrs": {}, "parents": [] });
    json!([
        tenant(ORGAO_A),
        tenant(ORGAO_B),
        unidade("unidade-a1", ORGAO_A),
        unidade("unidade-a2", ORGAO_A),
        unidade("unidade-b1", ORGAO_B),
        grupo("participantes"),
        grupo("credenciais"),
        grupo("grantees"),
        pessoa(ANA, ORGAO_A, "unidade-a1"),
        pessoa(CAIO, ORGAO_A, "unidade-a2"),
        pessoa(BRUNO, ORGAO_B, "unidade-b1"),
        {
            "uid": p("Case", PROCESSO),
            "attrs": {
                "tenant": e("Tenant", ORGAO_A),
                "ownerUnit": e("OrgUnit", "unidade-a1"),
                "participants": e("Group", "participantes"),
                "explicitCredentials": e("Group", "credenciais"),
                "activeGrantees": e("Group", "grantees"),
            },
            "parents": [],
        },
        {
            "uid": p("Document", DOCUMENTO),
            "attrs": {
                "tenant": e("Tenant", ORGAO_A),
                "case": e("Case", PROCESSO),
                "accessLevel": c.acesso,
                "classificationGrade": c.grau,
            },
            "parents": [],
        },
    ])
    .to_string()
}

fn ctx(pessoa: &str, tenant: &str, via: ActingVia) -> RequestContext {
    let t: TenantId = tenant.parse().expect("tenant");
    let p: PersonId = pessoa.parse().expect("pessoa");
    RequestContext::new(t, p, via, "sessao-de-teste", None).expect("contexto")
}

fn documento() -> Resource {
    Resource {
        kind: ResourceKind::Document,
        id: DOCUMENTO.parse::<Id128>().expect("id"),
    }
}

fn processo() -> Resource {
    Resource {
        kind: ResourceKind::Case,
        id: PROCESSO.parse::<Id128>().expect("id"),
    }
}

fn decidir_em(
    az: &Authorizer,
    c: &Cenario,
    pessoa: &str,
    tenant: &str,
    via: ActingVia,
    acao: &str,
    recurso: Resource,
) -> Decision {
    let ents = az
        .entities_from_json(&entidades(c))
        .expect("entidades válidas pelo esquema");
    az.check(
        &ctx(pessoa, tenant, via),
        acao,
        recurso,
        &ents,
        &Registro::default(),
    )
}

fn decidir(
    az: &Authorizer,
    c: &Cenario,
    pessoa: &str,
    tenant: &str,
    via: ActingVia,
    acao: &str,
) -> Decision {
    let ents = az
        .entities_from_json(&entidades(c))
        .expect("entidades válidas pelo esquema");
    az.check(
        &ctx(pessoa, tenant, via),
        acao,
        documento(),
        &ents,
        &Registro::default(),
    )
}

fn le(c: &Cenario, pessoa: &str, tenant: &str) -> bool {
    decidir(
        &autorizador(),
        c,
        pessoa,
        tenant,
        ActingVia::Ui,
        "document.read",
    ) == Decision::Allow
}

#[test]
fn adr_0006_esquema_e_politicas_validam_em_modo_estrito() {
    autorizador();
}

#[test]
fn adr_0006_leitura_no_proprio_orgao() {
    // Público e não classificado: qualquer pessoa do órgão.
    assert!(le(&Cenario::default(), CAIO, ORGAO_A));
    // Restrito: unidade dona ou participante; outra unidade sem participação, não.
    let restrito = Cenario {
        acesso: "restricted",
        ..Cenario::default()
    };
    assert!(le(&restrito, ANA, ORGAO_A), "unidade dona");
    assert!(
        !le(&restrito, CAIO, ORGAO_A),
        "outra unidade sem participação"
    );
    let participante = Cenario {
        acesso: "restricted",
        participantes: vec![CAIO],
        ..Cenario::default()
    };
    assert!(le(&participante, CAIO, ORGAO_A), "participante");
    // Sigiloso e Reservado: só credencial explícita, nem a unidade dona.
    for (acesso, grau) in [("confidential", "unclassified"), ("restricted", "reserved")] {
        let sem = Cenario {
            acesso,
            grau,
            ..Cenario::default()
        };
        assert!(!le(&sem, ANA, ORGAO_A), "{acesso}/{grau} sem credencial");
        let com = Cenario {
            acesso,
            grau,
            credenciais: vec![ANA],
            ..Cenario::default()
        };
        assert!(le(&com, ANA, ORGAO_A), "{acesso}/{grau} com credencial");
    }
}

#[test]
fn adr_0032_leitura_entre_orgaos_so_com_grant_vigente() {
    // Sem grant (inclui grant vencido ou revogado, que o carregador não põe em
    // activeGrantees): negado, mesmo para documento público.
    assert!(!le(&Cenario::default(), BRUNO, ORGAO_B), "sem grant");
    // Grant à pessoa ou ao órgão dela: lê não classificado e não sigiloso.
    for grantee in [("Person", BRUNO), ("Tenant", ORGAO_B)] {
        let c = Cenario {
            acesso: "restricted",
            grantees: vec![grantee],
            ..Cenario::default()
        };
        assert!(le(&c, BRUNO, ORGAO_B), "grant a {grantee:?}");
    }
    // Com grant, sigiloso e Reservado continuam negados.
    for (acesso, grau) in [("confidential", "unclassified"), ("public", "reserved")] {
        let c = Cenario {
            acesso,
            grau,
            grantees: vec![("Person", BRUNO)],
            credenciais: vec![BRUNO],
            ..Cenario::default()
        };
        assert!(!le(&c, BRUNO, ORGAO_B), "{acesso}/{grau} entre órgãos");
    }
}

#[test]
fn a3_cada_acao_negada_fora_dos_canais_humanos() {
    let (az, _dir) = autorizador_com_permite_tudo();
    for recurso in [documento(), processo()] {
        for acao in A3 {
            // P-45: A3 só por canal humano; `api` também é negado.
            for via in [
                ActingVia::Ai,
                ActingVia::Mcp,
                ActingVia::Extension,
                ActingVia::Api,
            ] {
                let d = decidir_em(&az, &Cenario::default(), ANA, ORGAO_A, via, acao, recurso);
                assert_eq!(
                    d,
                    Decision::Deny {
                        policies: vec!["a3_bloqueio".into()],
                        errors: vec![]
                    },
                    "{acao} via {} em {:?}",
                    via.as_str(),
                    recurso.kind
                );
            }
            // Pelos canais humanos a política de teste permite: o forbid não é negação geral.
            for via in [ActingVia::Ui, ActingVia::Mobile] {
                let d = decidir_em(&az, &Cenario::default(), ANA, ORGAO_A, via, acao, recurso);
                assert_eq!(d, Decision::Allow, "{acao} em {:?}", recurso.kind);
            }
        }
    }
}

#[test]
fn rf_org_06_papeis_conflitantes_negam_toda_acao() {
    let (az, _dir) = autorizador_com_permite_tudo();
    let c = Cenario {
        conflito: vec![ANA],
        ..Cenario::default()
    };
    for acao in ["document.read", "signature.sign"] {
        let d = decidir(&az, &c, ANA, ORGAO_A, ActingVia::Ui, acao);
        assert_eq!(
            d,
            Decision::Deny {
                policies: vec!["segregacao_funcoes".into()],
                errors: vec![]
            },
            "{acao}"
        );
    }
}

#[test]
fn adr_0043_toda_negativa_vai_para_o_registro_com_a_politica() {
    let az = autorizador();
    let ents = az
        .entities_from_json(&entidades(&Cenario::default()))
        .expect("entidades");
    let registro = Registro::default();
    // Negação padrão (nenhum permit se aplica): registrada sem política.
    let d = az.check(
        &ctx(BRUNO, ORGAO_B, ActingVia::Ui),
        "document.read",
        documento(),
        &ents,
        &registro,
    );
    assert!(matches!(d, Decision::Deny { .. }));
    // forbid A3: registrada com a política.
    az.check(
        &ctx(ANA, ORGAO_A, ActingVia::Ai),
        "signature.sign",
        documento(),
        &ents,
        &registro,
    );
    // Permitido: não registra.
    az.check(
        &ctx(ANA, ORGAO_A, ActingVia::Ui),
        "document.read",
        documento(),
        &ents,
        &registro,
    );
    let r = registro.0.borrow();
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].action, "document.read");
    assert_eq!(r[0].policies, Vec::<String>::new());
    assert_eq!(r[1].policies, vec!["a3_bloqueio".to_owned()]);
    assert_eq!(r[1].ctx.acting_via(), ActingVia::Ai);
}

#[test]
fn adr_0006_acao_fora_do_esquema_nega_com_erro() {
    let d = decidir(
        &autorizador(),
        &Cenario::default(),
        ANA,
        ORGAO_A,
        ActingVia::Ui,
        "document.delete_all",
    );
    let Decision::Deny { errors, .. } = d else {
        panic!("deveria negar")
    };
    assert_ne!(errors, Vec::<String>::new());
}

#[test]
fn adr_0006_politica_invalida_impede_a_carga() {
    for (nome, texto, esperado) in [
        (
            "sem_id.cedar",
            "permit (principal, action, resource);",
            "sem @id",
        ),
        (
            "atributo.cedar",
            "@id(\"x\")\npermit (principal, action == Action::\"document.read\", resource) when { resource.inexistente == 1 };",
            "validação estrita",
        ),
        (
            "repetido.cedar",
            "@id(\"a3_bloqueio\")\npermit (principal, action, resource);",
            "@id repetido",
        ),
    ] {
        let dir = tempfile_dir::Dir::new();
        for e in std::fs::read_dir(politicas()).expect("policies/") {
            let p = e.expect("entrada").path();
            std::fs::copy(&p, dir.path().join(p.file_name().expect("nome"))).expect("cópia");
        }
        std::fs::write(dir.path().join(nome), texto).expect("escrita");
        let erro = Authorizer::from_dir(dir.path()).err().expect(nome);
        assert!(erro.to_string().contains(esperado), "{nome}: {erro}");
        let _: &AuthzError = &erro;
    }
}

#[test]
fn adr_0006_entidade_fora_do_esquema_e_recusada() {
    let az = autorizador();
    let invalida =
        json!([{ "uid": p("Person", ANA), "attrs": { "tenant": "texto" }, "parents": [] }]);
    assert!(az.entities_from_json(&invalida.to_string()).is_err());
}

#[test]
fn rnf_01_orgao_da_pessoa_vem_do_contexto_nao_das_entidades() {
    // Ana é de A nas entidades; um contexto de B (JWT de outro órgão) não pode usar a
    // entidade dela para ler como se fosse de A.
    let d = decidir(
        &autorizador(),
        &Cenario::default(),
        ANA,
        ORGAO_B,
        ActingVia::Ui,
        "document.read",
    );
    let Decision::Deny { errors, .. } = d else {
        panic!("deveria negar")
    };
    assert!(
        errors.iter().any(|e| e.contains("órgão diferente")),
        "{errors:?}"
    );
}

#[test]
fn adr_0006_pessoa_sem_entidade_nega() {
    let ninguem = "01940000-0000-7000-8000-0000000000ff";
    let d = decidir(
        &autorizador(),
        &Cenario::default(),
        ninguem,
        ORGAO_A,
        ActingVia::Ui,
        "document.read",
    );
    assert!(matches!(d, Decision::Deny { .. }), "{d:?}");
}

#[test]
fn adr_0032_nivel_de_acesso_desconhecido_nao_passa_entre_orgaos() {
    for acesso in ["sigiloso", "Confidential", ""] {
        let c = Cenario {
            acesso,
            grantees: vec![("Person", BRUNO)],
            ..Cenario::default()
        };
        assert!(!le(&c, BRUNO, ORGAO_B), "{acesso:?}");
    }
}

#[test]
fn adr_0006_carga_exige_politicas_obrigatorias_e_recusa_templates() {
    for (remover, extra, esperado) in [
        (
            Some("a3_bloqueio.cedar"),
            None,
            "obrigatória ausente: a3_bloqueio",
        ),
        (
            Some("segregacao_funcoes.cedar"),
            None,
            "obrigatória ausente: segregacao_funcoes",
        ),
        (
            None,
            Some("@id(\"t\")\npermit (principal == ?principal, action, resource);"),
            "templates não são aceitos",
        ),
    ] {
        let dir = tempfile_dir::Dir::new();
        for e in std::fs::read_dir(politicas()).expect("policies/") {
            let p = e.expect("entrada").path();
            if Some(p.file_name().expect("nome").to_str().expect("utf-8")) == remover {
                continue;
            }
            std::fs::copy(&p, dir.path().join(p.file_name().expect("nome"))).expect("cópia");
        }
        if let Some(texto) = extra {
            std::fs::write(dir.path().join("zz_template.cedar"), texto).expect("escrita");
        }
        let erro = Authorizer::from_dir(dir.path()).err().expect(esperado);
        assert!(erro.to_string().contains(esperado), "{erro}");
    }
}
