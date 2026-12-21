//! Teste de contrato da porta `ObjectStore` (seção 3.1 do plano do M0; ADR 0024; ADR
//! 0026, item 8). Suíte genérica: todo adaptador (`SeaweedFS` na F08; S3, GCS, Azure Blob e
//! Ceph RGW depois) a chama contra um armazenamento real, com bucket de versionamento e
//! Object Lock ligados e credencial da aplicação **sem** *bypass governance*.
//!
//! Se CT-03, CT-04, CT-05 ou CT-07 falharem, o adaptador não é mesclado e segue o
//! procedimento da seção 3.1 (troca de *backend* por ADR). O CT-10 (filer inalcançável)
//! é do perfil `compose` e fica em `deploy/compose/testes/fumaca.sh`.

use std::future::Future;
use std::time::Duration;

use jequitiba_crypto::digest::sha256;

use crate::platform::domain::object_store::{
    ObjectKey, ObjectStore, ObjectStoreError, RetentionMode, UtcTime, VersionId,
};

/// Operações que só o teste de contrato usa: o que a aplicação nunca faz (apagar versão,
/// reduzir retenção, *bypass*), para provar que o armazenamento recusa.
pub trait ContractProbe: ObjectStore {
    /// `DELETE` sem `versionId`: cria marcador de exclusão e devolve a versão dele.
    fn delete_current(
        &self,
        key: &ObjectKey,
    ) -> impl Future<Output = Result<Option<VersionId>, ObjectStoreError>> + Send;

    /// `DELETE ?versionId`, com ou sem `x-amz-bypass-governance-retention: true`.
    fn delete_version(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        bypass_governance: bool,
    ) -> impl Future<Output = Result<(), ObjectStoreError>> + Send;

    /// Grava a retenção COMPLIANCE sem a guarda da porta (para tentar reduzi-la).
    fn put_retention_raw(
        &self,
        key: &ObjectKey,
        version: &VersionId,
        until: UtcTime,
    ) -> impl Future<Output = Result<(), ObjectStoreError>> + Send;

    /// Versões da chave: (versão, é marcador de exclusão).
    fn list_versions(
        &self,
        key: &ObjectKey,
    ) -> impl Future<Output = Result<Vec<(VersionId, bool)>, ObjectStoreError>> + Send;

    /// Lê a URL sem credencial; erro com o código HTTP se recusada.
    fn fetch_url(
        &self,
        url: &str,
    ) -> impl Future<Output = Result<Vec<u8>, ObjectStoreError>> + Send;
}

/// Resultado de um caso.
pub type CaseResult = Result<(), String>;

macro_rules! confere {
    ($cond:expr, $($msg:tt)+) => {
        if !$cond {
            return Err(format!($($msg)+));
        }
    };
}

fn chave(prefixo: &str, caso: &str) -> Result<ObjectKey, String> {
    ObjectKey::new(&format!("{prefixo}/{caso}")).map_err(|e| e.to_string())
}

fn hex_sha256(b: &[u8]) -> String {
    super::sigv4::hex(&sha256(b).value)
}

fn negado<T: std::fmt::Debug>(r: &Result<T, ObjectStoreError>) -> bool {
    matches!(r, Err(ObjectStoreError::Denied(_)))
}

/// CT-01 · gravar com retenção (ADR 0024; ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct01_gravar_com_retencao<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct01")?;
    let ate = UtcTime::now().plus_secs(86_400);
    let v = store.put(&k, b"CT-01 conteudo sintetico", Some(ate)).await;
    let v = v.map_err(|e| format!("put: {e}"))?;
    let r = store
        .retention(&k, &v.version)
        .await
        .map_err(|e| e.to_string())?;
    confere!(
        r.is_some_and(|r| r.mode == RetentionMode::Compliance && r.until == ate),
        "retenção lida {r:?}, esperada COMPLIANCE até {ate:?}"
    );
    Ok(())
}

/// CT-02 · marcador de exclusão: `DELETE` sem `versionId` é aceito e a versão original
/// continua legível, com o mesmo SHA-256 (ADR 0024; ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct02_marcador_de_exclusao<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct02")?;
    let conteudo = b"CT-02 conteudo sintetico";
    let v = store
        .put(&k, conteudo, Some(UtcTime::now().plus_secs(86_400)))
        .await
        .map_err(|e| format!("put: {e}"))?;
    let marcador = store
        .delete_current(&k)
        .await
        .map_err(|e| format!("delete: {e}"))?;
    let lido = store
        .get(&k, &v.version)
        .await
        .map_err(|e| format!("get v1: {e}"))?;
    confere!(
        hex_sha256(&lido.bytes) == hex_sha256(conteudo),
        "a versão original mudou"
    );
    let versoes = store.list_versions(&k).await.map_err(|e| e.to_string())?;
    confere!(
        versoes.iter().any(|(id, m)| id == &v.version && !m),
        "a lista de versões não tem a original: {versoes:?}"
    );
    confere!(
        versoes
            .iter()
            .any(|(id, m)| *m && marcador.as_ref().is_none_or(|x| x == id)),
        "a lista de versões não tem o marcador: {versoes:?}"
    );
    Ok(())
}

/// CT-03 · exclusão da versão travada (`DELETE ?versionId`) é recusada e a versão continua
/// íntegra (ADR 0024; ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct03_exclusao_da_versao_travada<P: ContractProbe>(
    store: &P,
    prefixo: &str,
) -> CaseResult {
    let k = chave(prefixo, "ct03")?;
    let conteudo = b"CT-03 conteudo sintetico";
    let v = store
        .put(&k, conteudo, Some(UtcTime::now().plus_secs(86_400)))
        .await
        .map_err(|e| format!("put: {e}"))?;
    let r = store.delete_version(&k, &v.version, false).await;
    confere!(
        negado(&r),
        "exclusão da versão travada não foi recusada: {r:?}"
    );
    let lido = store
        .get(&k, &v.version)
        .await
        .map_err(|e| format!("get: {e}"))?;
    confere!(
        lido.bytes == conteudo,
        "versão alterada depois da tentativa"
    );
    Ok(())
}

/// CT-04 · exclusão com *bypass governance* é recusada no modo COMPLIANCE (ADR 0024; ADR
/// 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct04_exclusao_com_bypass<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct04")?;
    let v = store
        .put(
            &k,
            b"CT-04 conteudo sintetico",
            Some(UtcTime::now().plus_secs(86_400)),
        )
        .await
        .map_err(|e| format!("put: {e}"))?;
    let r = store.delete_version(&k, &v.version, true).await;
    confere!(negado(&r), "exclusão com bypass não foi recusada: {r:?}");
    store
        .get(&k, &v.version)
        .await
        .map_err(|e| format!("get depois do bypass: {e}"))?;
    Ok(())
}

/// CT-05 · reduzir a retenção é recusado e a data não muda (ADR 0024; ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct05_reduzir_a_retencao<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct05")?;
    let ate = UtcTime::now().plus_secs(86_400);
    let v = store
        .put(&k, b"CT-05 conteudo sintetico", Some(ate))
        .await
        .map_err(|e| format!("put: {e}"))?;
    let r = store
        .put_retention_raw(&k, &v.version, UtcTime::now().plus_secs(3600))
        .await;
    confere!(negado(&r), "redução de retenção não foi recusada: {r:?}");
    let depois = store
        .retention(&k, &v.version)
        .await
        .map_err(|e| e.to_string())?;
    confere!(
        depois.is_some_and(|r| r.until == ate),
        "a data de retenção mudou: {depois:?}"
    );
    // A guarda da porta recusa antes de ir ao armazenamento.
    let g = store
        .extend_retention(&k, &v.version, UtcTime::now().plus_secs(3600))
        .await;
    confere!(
        matches!(g, Err(ObjectStoreError::InvalidArgument(_))),
        "extend_retention aceitou data menor: {g:?}"
    );
    Ok(())
}

/// CT-06 · estender a retenção é aceito (ADR 0024; ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct06_estender_a_retencao<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct06")?;
    let v = store
        .put(
            &k,
            b"CT-06 conteudo sintetico",
            Some(UtcTime::now().plus_secs(86_400)),
        )
        .await
        .map_err(|e| format!("put: {e}"))?;
    let nova = UtcTime::now().plus_secs(2 * 86_400);
    store
        .extend_retention(&k, &v.version, nova)
        .await
        .map_err(|e| format!("extend: {e}"))?;
    let r = store
        .retention(&k, &v.version)
        .await
        .map_err(|e| e.to_string())?;
    confere!(
        r.is_some_and(|r| r.until == nova),
        "nova data não foi gravada: {r:?}"
    );
    Ok(())
}

/// CT-07 · retenção legal: com ela, a exclusão é recusada; sem ela, aceita (ADR 0024; ADR
/// 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct07_retencao_legal<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct07")?;
    let v = store
        .put(&k, b"CT-07 conteudo sintetico", None)
        .await
        .map_err(|e| format!("put: {e}"))?;
    store
        .legal_hold(&k, &v.version, true)
        .await
        .map_err(|e| format!("legal_hold(on): {e}"))?;
    let r = store.delete_version(&k, &v.version, false).await;
    confere!(
        negado(&r),
        "exclusão sob retenção legal não foi recusada: {r:?}"
    );
    store
        .legal_hold(&k, &v.version, false)
        .await
        .map_err(|e| format!("legal_hold(off): {e}"))?;
    store
        .delete_version(&k, &v.version, false)
        .await
        .map_err(|e| format!("exclusão sem retenção legal: {e}"))?;
    Ok(())
}

/// CT-08 · retenção vencida: depois do vencimento a exclusão é aceita (ADR 0024; ADR
/// 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct08_retencao_vencida<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct08")?;
    // Aquece o caminho de gravação (a primeira num bucket novo pode alocar volume).
    store
        .put(&chave(prefixo, "ct08-aquece")?, b"aquecimento", None)
        .await
        .map_err(|e| format!("put de aquecimento: {e}"))?;
    let ate = UtcTime::now().plus_secs(5);
    let v = store
        .put(&k, b"CT-08 conteudo sintetico", Some(ate))
        .await
        .map_err(|e| format!("put: {e}"))?;
    // A recusa antes do vencimento só é conferida se ainda houver folga: a primeira
    // gravação num bucket novo pode levar segundos (alocação de volume).
    let mut ja_apagada = false;
    if UtcTime::now() < ate.plus_secs(-1) {
        let antes = store.delete_version(&k, &v.version, false).await;
        // Se a resposta chegou depois do vencimento, a aceitação é legítima.
        if UtcTime::now() < ate {
            confere!(
                negado(&antes),
                "exclusão aceita antes do vencimento: {antes:?}"
            );
        }
        ja_apagada = antes.is_ok();
    } else {
        eprintln!(
            "CT-08: recusa antes do vencimento não conferida (gravação lenta); o CT-03 a cobre"
        );
    }
    let espera = ate.unix() + 2 - UtcTime::now().unix();
    if let Ok(espera) = u64::try_from(espera) {
        tokio::time::sleep(Duration::from_secs(espera)).await;
    }
    let depois = store.delete_version(&k, &v.version, false).await;
    confere!(
        depois.is_ok() || (ja_apagada && matches!(depois, Err(ObjectStoreError::NotFound))),
        "exclusão depois do vencimento: {depois:?}"
    );
    Ok(())
}

/// CT-09 · URL pré-assinada de 60 s: lê dentro da validade e é recusada depois (ADR 0024;
/// ADR 0026, item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct09_url_pre_assinada<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct09")?;
    let conteudo = b"CT-09 conteudo sintetico";
    let v = store
        .put(&k, conteudo, None)
        .await
        .map_err(|e| format!("put: {e}"))?;
    let url = store
        .presigned_get(&k, &v.version, 60)
        .map_err(|e| e.to_string())?;
    let lido = store
        .fetch_url(&url)
        .await
        .map_err(|e| format!("dentro da validade: {e}"))?;
    confere!(lido == conteudo, "conteúdo diferente pela URL");
    // Assinatura adulterada é recusada.
    let adulterada = format!("{}0", &url[..url.len() - 1]);
    let r = store.fetch_url(&adulterada).await;
    confere!(r.is_err(), "URL adulterada foi aceita");
    tokio::time::sleep(Duration::from_secs(62)).await;
    let r = store.fetch_url(&url).await;
    confere!(negado(&r), "URL vencida não foi recusada: {r:?}");
    Ok(())
}

/// CT-11 · hash com algoritmo identificado: `hash_alg = sha-256` e o valor confere; nova
/// gravação cria nova versão e a antiga mantém seu hash (ADR 0042; ADR 0024; ADR 0026,
/// item 8).
///
/// # Errors
///
/// Descrição da divergência.
pub async fn ct11_hash_com_algoritmo<P: ContractProbe>(store: &P, prefixo: &str) -> CaseResult {
    let k = chave(prefixo, "ct11")?;
    let a = b"CT-11 conteudo sintetico A";
    let b = b"CT-11 conteudo sintetico B";
    let va = store
        .put(&k, a, None)
        .await
        .map_err(|e| format!("put A: {e}"))?;
    let la = store
        .get(&k, &va.version)
        .await
        .map_err(|e| format!("get A: {e}"))?;
    confere!(la.hash.alg == "sha-256", "hash_alg = {}", la.hash.alg);
    confere!(la.hash.hex == hex_sha256(&la.bytes), "hash não confere");
    let vb = store
        .put(&k, b, None)
        .await
        .map_err(|e| format!("put B: {e}"))?;
    confere!(vb.version != va.version, "a nova gravação não criou versão");
    let la2 = store
        .get(&k, &va.version)
        .await
        .map_err(|e| format!("get A de novo: {e}"))?;
    confere!(
        la2.bytes == a && la2.hash.hex == hex_sha256(a),
        "a versão antiga mudou"
    );
    let lb = store
        .get(&k, &vb.version)
        .await
        .map_err(|e| format!("get B: {e}"))?;
    confere!(lb.hash.hex == hex_sha256(b), "hash da versão nova");
    Ok(())
}

/// Roda todos os casos (CT-08 e CT-09 em paralelo com os demais, por esperarem o
/// relógio) e devolve o resultado de cada um, pelo nome.
pub async fn run_all<P: ContractProbe>(
    store: &P,
    prefixo: &str,
) -> Vec<(&'static str, CaseResult)> {
    let lentos = async {
        tokio::join!(
            ct08_retencao_vencida(store, prefixo),
            ct09_url_pre_assinada(store, prefixo)
        )
    };
    let rapidos = async {
        vec![
            ("CT-01", ct01_gravar_com_retencao(store, prefixo).await),
            ("CT-02", ct02_marcador_de_exclusao(store, prefixo).await),
            (
                "CT-03",
                ct03_exclusao_da_versao_travada(store, prefixo).await,
            ),
            ("CT-04", ct04_exclusao_com_bypass(store, prefixo).await),
            ("CT-05", ct05_reduzir_a_retencao(store, prefixo).await),
            ("CT-06", ct06_estender_a_retencao(store, prefixo).await),
            ("CT-07", ct07_retencao_legal(store, prefixo).await),
            ("CT-11", ct11_hash_com_algoritmo(store, prefixo).await),
        ]
    };
    let ((c8, c9), mut todos) = tokio::join!(lentos, rapidos);
    todos.push(("CT-08", c8));
    todos.push(("CT-09", c9));
    todos
}
