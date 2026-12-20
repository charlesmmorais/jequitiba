//! Autorização in-process com Cedar (ADR 0006; seção 11; F07 do M0).
//!
//! Toda ação passa por [`Authorizer::check`]. As políticas e o esquema vêm de `policies/`
//! (caminho crítico) e são validados em modo estrito na carga: política inválida, ou que
//! não bate com o esquema, impede a inicialização. O principal e o canal (`actingVia`)
//! vêm sempre do [`RequestContext`], nunca do chamador. Qualquer erro de avaliação nega
//! (falha fechada). Toda negativa vai para o [`DenialSink`], que a F09 grava no
//! `access_log` com a política que negou (ADR 0043).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use cedar_policy::{
    Authorizer as CedarAuthorizer, Context, Decision as CedarDecision, Entities, EntityId,
    EntityTypeName, EntityUid, EvalResult, PolicyId, PolicySet, Request, RestrictedExpression,
    Schema, ValidationMode, Validator,
};

use crate::platform::domain::request_context::{Id128, RequestContext};

/// Tipo de recurso das políticas (esquema `policies/jequitiba.cedarschema`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    /// Documento.
    Document,
    /// Processo.
    Case,
}

impl ResourceKind {
    const fn type_name(self) -> &'static str {
        match self {
            Self::Document => "Document",
            Self::Case => "Case",
        }
    }
}

/// Recurso alvo de uma ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resource {
    /// Tipo.
    pub kind: ResourceKind,
    /// Identificador.
    pub id: Id128,
}

/// Resultado de uma autorização.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Permitido.
    Allow,
    /// Negado. `policies` lista as políticas `forbid` que negaram; vazia quando nenhuma
    /// `permit` se aplicou (negação padrão). `errors` traz erros de avaliação, que também
    /// negam.
    Deny {
        /// Políticas que determinaram a negativa.
        policies: Vec<String>,
        /// Erros de avaliação.
        errors: Vec<String>,
    },
}

/// Registro de uma negativa, para o `access_log` (ADR 0043).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Denial {
    /// Contexto da requisição negada.
    pub ctx: RequestContext,
    /// Ação pedida.
    pub action: String,
    /// Recurso.
    pub resource: Resource,
    /// Políticas que negaram (vazia = negação padrão).
    pub policies: Vec<String>,
    /// Erros de avaliação.
    pub errors: Vec<String>,
}

/// Destino das negativas. Na F09, o `access_log`; até lá, a implementação de quem
/// chama. Toda negativa de [`Authorizer::check`] passa por aqui.
pub trait DenialSink {
    /// Registra uma negativa.
    fn record(&self, denial: Denial);
}

/// Políticas sem as quais o `core` não sobe: o bloqueio A3 (regra inviolável) e a
/// segregação de funções (RF-ORG-06).
pub const POLITICAS_OBRIGATORIAS: &[&str] = &["a3_bloqueio", "segregacao_funcoes"];

/// Políticas e esquema validados.
pub struct Authorizer {
    schema: Schema,
    policies: PolicySet,
    cedar: CedarAuthorizer,
}

/// Erro ao carregar políticas ou entidades.
#[derive(Debug, thiserror::Error)]
pub enum AuthzError {
    /// Arquivo ilegível ou diretório sem o esquema.
    #[error("políticas: {0}")]
    Load(String),
    /// Esquema inválido.
    #[error("esquema Cedar inválido: {0}")]
    Schema(String),
    /// Política inválida ou sem `@id`.
    #[error("política Cedar inválida: {0}")]
    Policy(String),
    /// Política que não passa na validação estrita contra o esquema.
    #[error("validação estrita das políticas falhou: {0}")]
    Validation(String),
    /// Entidades que não batem com o esquema.
    #[error("entidades inválidas: {0}")]
    Entities(String),
}

impl Authorizer {
    /// Carrega `*.cedarschema` (exatamente um) e todos os `*.cedar` do diretório e os
    /// valida em modo estrito. Toda política precisa de `@id("…")` único, que vira o seu
    /// identificador nos registros de negativa.
    ///
    /// # Errors
    ///
    /// [`AuthzError`] se algo não ler, não analisar ou não validar (inclusive avisos).
    pub fn from_dir(dir: &Path) -> Result<Self, AuthzError> {
        let mut arquivos: Vec<_> = fs::read_dir(dir)
            .map_err(|e| AuthzError::Load(format!("{}: {e}", dir.display())))?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()
            .map_err(|e| AuthzError::Load(format!("{}: {e}", dir.display())))?;
        arquivos.sort();
        let esquemas: Vec<_> = arquivos
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "cedarschema"))
            .collect();
        let [esquema] = esquemas.as_slice() else {
            return Err(AuthzError::Load(format!(
                "esperado exatamente um .cedarschema em {}",
                dir.display()
            )));
        };
        let texto = ler(esquema)?;
        let (schema, avisos) =
            Schema::from_cedarschema_str(&texto).map_err(|e| AuthzError::Schema(e.to_string()))?;
        let avisos: Vec<String> = avisos.map(|w| w.to_string()).collect();
        if !avisos.is_empty() {
            return Err(AuthzError::Schema(avisos.join("; ")));
        }

        let mut policies = PolicySet::new();
        let mut ids = BTreeSet::new();
        for arq in arquivos
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "cedar"))
        {
            let texto = ler(arq)?;
            let lidas = PolicySet::from_str(&texto)
                .map_err(|e| AuthzError::Policy(format!("{}: {e}", arq.display())))?;
            if lidas.templates().next().is_some() {
                return Err(AuthzError::Policy(format!(
                    "{}: templates não são aceitos",
                    arq.display()
                )));
            }
            for p in lidas.policies() {
                let Some(id) = p.annotation("id") else {
                    return Err(AuthzError::Policy(format!(
                        "{}: política sem @id",
                        arq.display()
                    )));
                };
                if !ids.insert(id.to_owned()) {
                    return Err(AuthzError::Policy(format!("@id repetido: {id}")));
                }
                let renomeada = p.new_id(PolicyId::new(id));
                policies
                    .add(renomeada)
                    .map_err(|e| AuthzError::Policy(e.to_string()))?;
            }
        }
        for obrigatoria in POLITICAS_OBRIGATORIAS {
            if !ids.contains(*obrigatoria) {
                return Err(AuthzError::Policy(format!(
                    "política obrigatória ausente: {obrigatoria}"
                )));
            }
        }
        let resultado = Validator::new(schema.clone()).validate(&policies, ValidationMode::Strict);
        let problemas: Vec<String> = resultado
            .validation_errors()
            .map(ToString::to_string)
            .chain(resultado.validation_warnings().map(ToString::to_string))
            .collect();
        if !problemas.is_empty() {
            return Err(AuthzError::Validation(problemas.join("; ")));
        }
        Ok(Self {
            schema,
            policies,
            cedar: CedarAuthorizer::new(),
        })
    }

    /// Converte entidades no formato JSON do Cedar, validando-as contra o esquema.
    ///
    /// # Errors
    ///
    /// [`AuthzError::Entities`] se não baterem com o esquema.
    pub fn entities_from_json(&self, json: &str) -> Result<Entities, AuthzError> {
        Entities::from_json_str(json, Some(&self.schema))
            .map_err(|e| AuthzError::Entities(e.to_string()))
    }

    /// Decide se a pessoa do contexto pode fazer `action` sobre `resource`. Negativas vão
    /// para o `sink`. Ação fora do esquema, entidade inválida ou erro de avaliação negam.
    pub fn check(
        &self,
        ctx: &RequestContext,
        action: &str,
        resource: Resource,
        entities: &Entities,
        sink: &dyn DenialSink,
    ) -> Decision {
        let decisao = self.decide(ctx, action, resource, entities);
        if let Decision::Deny { policies, errors } = &decisao {
            sink.record(Denial {
                ctx: ctx.clone(),
                action: action.to_owned(),
                resource,
                policies: policies.clone(),
                errors: errors.clone(),
            });
        }
        decisao
    }

    fn decide(
        &self,
        ctx: &RequestContext,
        action: &str,
        resource: Resource,
        entities: &Entities,
    ) -> Decision {
        let negar = |e: String| Decision::Deny {
            policies: Vec::new(),
            errors: vec![e],
        };
        let principal = match uid("Person", &ctx.person_id().to_string()) {
            Ok(u) => u,
            Err(e) => return negar(e),
        };
        let acao = match uid("Action", action) {
            Ok(u) => u,
            Err(e) => return negar(e),
        };
        let recurso = match uid(resource.kind.type_name(), &resource.id.to_string()) {
            Ok(u) => u,
            Err(e) => return negar(e),
        };
        let contexto = match Context::from_pairs([(
            "actingVia".to_owned(),
            RestrictedExpression::new_string(ctx.acting_via().as_str().to_owned()),
        )]) {
            Ok(c) => c,
            Err(e) => return negar(e.to_string()),
        };
        // O órgão da pessoa vem do contexto (JWT validado), nunca só das entidades: se o
        // carregador ou um cache entregar a pessoa com outro órgão, nega.
        let tenant_ok = entities
            .get(&principal)
            .and_then(|p| p.attr("tenant"))
            .is_some_and(|a| {
                matches!(a, Ok(EvalResult::EntityUid(u))
                if u.type_name().to_string() == "Tenant"
                    && u.id().unescaped() == ctx.tenant_id().to_string())
            });
        if !tenant_ok {
            return negar(
                "entidade da pessoa ausente ou com órgão diferente do contexto".to_owned(),
            );
        }
        let pedido = match Request::new(principal, acao, recurso, contexto, Some(&self.schema)) {
            Ok(r) => r,
            Err(e) => return negar(e.to_string()),
        };
        let resposta = self.cedar.is_authorized(&pedido, &self.policies, entities);
        let erros: Vec<String> = resposta
            .diagnostics()
            .errors()
            .map(ToString::to_string)
            .collect();
        match resposta.decision() {
            CedarDecision::Allow if erros.is_empty() => Decision::Allow,
            CedarDecision::Allow => Decision::Deny {
                policies: Vec::new(),
                errors: erros,
            },
            CedarDecision::Deny => Decision::Deny {
                policies: resposta
                    .diagnostics()
                    .reason()
                    .map(ToString::to_string)
                    .collect(),
                errors: erros,
            },
        }
    }
}

fn ler(p: &Path) -> Result<String, AuthzError> {
    fs::read_to_string(p).map_err(|e| AuthzError::Load(format!("{}: {e}", p.display())))
}

fn uid(tipo: &str, id: &str) -> Result<EntityUid, String> {
    let nome = EntityTypeName::from_str(tipo).map_err(|e| e.to_string())?;
    Ok(EntityUid::from_type_name_and_id(nome, EntityId::new(id)))
}
