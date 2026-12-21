//! Validação de JWT emitido pelo Keycloak (seção 11, item 1; ADR 0001; F06b).
//!
//! O `core` sempre valida o token diretamente pelas chaves públicas (JWKS) do emissor;
//! cabeçalhos do Envoy nunca são fonte de identidade. Só **RS256** é aceito (padrão do
//! Keycloak; ADR 0044, adendo 1): `alg` diferente, inclusive `none` ou `HS256`, é recusado antes de
//! qualquer verificação. Depois da assinatura, valem `exp` (obrigatório), `nbf` e `iat`
//! (com tolerância), `iss` exato e `aud` contendo a audiência esperada.

use aws_lc_rs::signature::{RSA_PKCS1_2048_8192_SHA256, RsaPublicKeyComponents};
use serde_json::{Map, Value};

use crate::Algorithm;

/// Tamanho máximo aceito para um token, em bytes.
pub const MAX_TOKEN_BYTES: usize = 8 * 1024;

/// Chave pública RSA do JWKS.
#[derive(Debug, Clone, PartialEq, Eq)]
struct RsaKey {
    kid: String,
    n: Vec<u8>,
    e: Vec<u8>,
}

/// Conjunto de chaves públicas do emissor (JWKS), só as RSA de assinatura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jwks {
    keys: Vec<RsaKey>,
}

impl Jwks {
    /// Lê o JWKS em JSON. Ignora chaves que não sejam RSA de assinatura (`use` ausente
    /// ou `sig`; `alg` ausente ou `RS256`).
    ///
    /// # Errors
    ///
    /// [`JwtError::Jwks`] se o JSON não for um JWKS ou não tiver chave utilizável.
    pub fn from_json(json: &str) -> Result<Self, JwtError> {
        let v: Value = serde_json::from_str(json).map_err(|e| JwtError::Jwks(e.to_string()))?;
        let lista = v
            .get("keys")
            .and_then(Value::as_array)
            .ok_or_else(|| JwtError::Jwks("sem a lista \"keys\"".into()))?;
        let mut keys = Vec::new();
        for k in lista {
            let texto = |c: &str| k.get(c).and_then(Value::as_str);
            let rsa = texto("kty") == Some("RSA");
            let uso_ok = texto("use").is_none_or(|u| u == "sig");
            let alg_ok = texto("alg").is_none_or(|a| a == "RS256");
            if !(rsa && uso_ok && alg_ok) {
                continue;
            }
            let (Some(kid), Some(n), Some(e)) = (texto("kid"), texto("n"), texto("e")) else {
                continue;
            };
            // Chave com `n` ou `e` inválido é ignorada, não derruba o conjunto: numa
            // rotação, uma chave ruim não pode tirar a autenticação do ar.
            let (Some(n), Some(e)) = (base64url(n), base64url(e)) else {
                continue;
            };
            keys.push(RsaKey {
                kid: kid.to_owned(),
                n,
                e,
            });
        }
        if keys.is_empty() {
            return Err(JwtError::Jwks("nenhuma chave RSA de assinatura".into()));
        }
        Ok(Self { keys })
    }
}

/// O que o token tem de cumprir além da assinatura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Validation {
    /// `iss` exigido (comparação exata).
    pub issuer: String,
    /// Audiência que `aud` tem de conter.
    pub audience: String,
    /// Tolerância de relógio, em segundos.
    pub leeway_secs: u64,
    /// Valor exigido na *claim* `typ` (no Keycloak, `Bearer` para token de acesso;
    /// recusa ID token e *refresh token* com a mesma audiência).
    pub token_type: String,
}

/// *Claims* de um token que passou por [`verify`]. Só [`verify`] constrói este tipo
/// (fora dos testes): quem recebe `VerifiedClaims` sabe que a assinatura e as datas
/// foram conferidas.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedClaims(Map<String, Value>);

impl VerifiedClaims {
    /// Valor de uma *claim*.
    #[must_use]
    pub fn get(&self, claim: &str) -> Option<&Value> {
        self.0.get(claim)
    }

    /// Texto de uma *claim*, se for texto.
    #[must_use]
    pub fn str(&self, claim: &str) -> Option<&str> {
        self.0.get(claim).and_then(Value::as_str)
    }

    /// Só para testes de quem consome as *claims* (feature `teste`; nunca em produção:
    /// o build normal não liga a feature).
    #[cfg(feature = "teste")]
    #[must_use]
    pub fn for_tests(claims: Map<String, Value>) -> Self {
        Self(claims)
    }
}

/// Texto vindo do cliente, curto e escapado, para mensagem de erro e `access_log`.
fn saneia(s: &str) -> String {
    let curto: String = s.chars().take(64).collect();
    format!("{curto:?}")
}

/// Valida o token e devolve as *claims*. `now` é o instante atual em segundos Unix.
///
/// # Errors
///
/// [`JwtError`] com o motivo; qualquer falha recusa o token (falha fechada).
pub fn verify(
    token: &str,
    jwks: &Jwks,
    val: &Validation,
    now: u64,
) -> Result<VerifiedClaims, JwtError> {
    if token.len() > MAX_TOKEN_BYTES {
        return Err(JwtError::Malformed("token grande demais".into()));
    }
    let mut partes = token.split('.');
    let (Some(cab), Some(carga), Some(sig), None) =
        (partes.next(), partes.next(), partes.next(), partes.next())
    else {
        return Err(JwtError::Malformed("não tem três partes".into()));
    };
    let header = json_objeto(cab, "cabeçalho")?;
    match header.get("alg").and_then(Value::as_str) {
        Some("RS256") => {}
        Some(outro) => return Err(JwtError::Algorithm(saneia(outro))),
        None => return Err(JwtError::Algorithm("ausente".into())),
    }
    if header.contains_key("crit") {
        return Err(JwtError::Malformed(
            "cabeçalho com \"crit\" não é aceito".into(),
        ));
    }
    let kid = header
        .get("kid")
        .and_then(Value::as_str)
        .ok_or_else(|| JwtError::Malformed("sem kid".into()))?;
    let chave = jwks
        .keys
        .iter()
        .find(|k| k.kid == kid)
        .ok_or_else(|| JwtError::UnknownKey(saneia(kid)))?;
    let assinatura =
        base64url(sig).ok_or_else(|| JwtError::Malformed("assinatura não é base64url".into()))?;
    let componentes = RsaPublicKeyComponents {
        n: chave.n.as_slice(),
        e: chave.e.as_slice(),
    };
    let entrada = &token[..cab.len() + 1 + carga.len()];
    componentes
        .verify(&RSA_PKCS1_2048_8192_SHA256, entrada.as_bytes(), &assinatura)
        .map_err(|_| JwtError::Signature)?;

    let claims = json_objeto(carga, "carga")?;
    // Data presente com tipo errado (fração, negativo, texto) é recusada, não ignorada.
    let numero = |c: &'static str| -> Result<Option<u64>, JwtError> {
        match claims.get(c) {
            None => Ok(None),
            Some(v) => v
                .as_u64()
                .map(Some)
                .ok_or_else(|| JwtError::Claims(format!("{c} não é inteiro sem sinal"))),
        }
    };
    let exp = numero("exp")?.ok_or_else(|| JwtError::Claims("sem exp".into()))?;
    if now > exp.saturating_add(val.leeway_secs) {
        return Err(JwtError::Expired);
    }
    if numero("nbf")?.is_some_and(|nbf| nbf > now.saturating_add(val.leeway_secs)) {
        return Err(JwtError::NotYetValid);
    }
    if numero("iat")?.is_some_and(|iat| iat > now.saturating_add(val.leeway_secs)) {
        return Err(JwtError::NotYetValid);
    }
    if claims.get("iss").and_then(Value::as_str) != Some(val.issuer.as_str()) {
        return Err(JwtError::Issuer);
    }
    let aud_ok = match claims.get("aud") {
        Some(Value::String(a)) => *a == val.audience,
        Some(Value::Array(lista)) => lista
            .iter()
            .any(|a| a.as_str() == Some(val.audience.as_str())),
        _ => false,
    };
    if !aud_ok {
        return Err(JwtError::Audience);
    }
    if claims.get("typ").and_then(Value::as_str) != Some(val.token_type.as_str()) {
        return Err(JwtError::TokenType);
    }
    Ok(VerifiedClaims(claims))
}

/// Algoritmo de assinatura de token aceito (para registro junto da decisão).
#[must_use]
pub const fn accepted_algorithm() -> Algorithm {
    Algorithm::Rs256
}

fn json_objeto(parte: &str, nome: &str) -> Result<Map<String, Value>, JwtError> {
    let bytes =
        base64url(parte).ok_or_else(|| JwtError::Malformed(format!("{nome} não é base64url")))?;
    match serde_json::from_slice(&bytes) {
        Ok(Value::Object(m)) => Ok(m),
        _ => Err(JwtError::Malformed(format!("{nome} não é objeto JSON"))),
    }
}

/// Decodifica base64url sem preenchimento (RFC 7515, seção 2). `None` se inválido.
#[must_use]
pub fn base64url(s: &str) -> Option<Vec<u8>> {
    fn valor(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some(u32::from(c - b'A')),
            b'a'..=b'z' => Some(u32::from(c - b'a') + 26),
            b'0'..=b'9' => Some(u32::from(c - b'0') + 52),
            b'-' => Some(62),
            b'_' => Some(63),
            _ => None,
        }
    }
    if s.len() % 4 == 1 {
        return None;
    }
    let mut saida = Vec::with_capacity(s.len() * 3 / 4);
    for bloco in s.as_bytes().chunks(4) {
        let mut acc: u32 = 0;
        for &c in bloco {
            acc = (acc << 6) | valor(c)?;
        }
        let bytes = acc.to_be_bytes();
        match bloco.len() {
            4 => saida.extend_from_slice(&bytes[1..4]),
            3 => {
                if acc & 0b11 != 0 {
                    return None;
                }
                saida.extend_from_slice(&((acc >> 2).to_be_bytes()[2..4]));
            }
            2 => {
                if acc & 0b1111 != 0 {
                    return None;
                }
                saida.push((acc >> 4).to_be_bytes()[3]);
            }
            _ => return None,
        }
    }
    Some(saida)
}

/// Motivo da recusa de um token.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum JwtError {
    /// JWKS ilegível ou sem chave utilizável.
    #[error("JWKS: {0}")]
    Jwks(String),
    /// Token malformado.
    #[error("token malformado: {0}")]
    Malformed(String),
    /// Algoritmo diferente de RS256.
    #[error("algoritmo não aceito: {0}")]
    Algorithm(String),
    /// `kid` que não está no JWKS.
    #[error("chave desconhecida: {0}")]
    UnknownKey(String),
    /// Assinatura inválida.
    #[error("assinatura inválida")]
    Signature,
    /// Token vencido.
    #[error("token vencido")]
    Expired,
    /// Token ainda não válido (`nbf` ou `iat` no futuro).
    #[error("token ainda não válido")]
    NotYetValid,
    /// Emissor diferente do esperado.
    #[error("emissor não aceito")]
    Issuer,
    /// Audiência esperada ausente.
    #[error("audiência não aceita")]
    Audience,
    /// Tipo de token (`typ`) diferente do exigido.
    #[error("tipo de token não aceito")]
    TokenType,
    /// *Claim* obrigatória ausente ou com tipo errado.
    #[error("claims: {0}")]
    Claims(String),
}

#[cfg(test)]
mod tests {
    use aws_lc_rs::rand::SystemRandom;
    use aws_lc_rs::rsa::KeySize;
    use aws_lc_rs::signature::{KeyPair, RSA_PKCS1_SHA256, RsaKeyPair};
    use serde_json::json;

    use super::{Jwks, JwtError, Validation, base64url, verify};

    const AGORA: u64 = 1_800_000_000;

    fn b64(bytes: &[u8]) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut s = String::new();
        for bloco in bytes.chunks(3) {
            let mut n = [0u8; 3];
            n[..bloco.len()].copy_from_slice(bloco);
            let v = (u32::from(n[0]) << 16) | (u32::from(n[1]) << 8) | u32::from(n[2]);
            for i in 0..=bloco.len() {
                s.push(char::from(T[((v >> (18 - 6 * i)) & 63) as usize]));
            }
        }
        s
    }

    /// (n, e) do DER `RSAPublicKey` (RFC 8017): `SEQUENCE { INTEGER n, INTEGER e }`.
    fn n_e(der: &[u8]) -> (Vec<u8>, Vec<u8>) {
        fn tlv(d: &[u8]) -> (u8, &[u8], &[u8]) {
            let tag = d[0];
            let (len, ini) = if d[1] < 0x80 {
                (usize::from(d[1]), 2)
            } else {
                let k = usize::from(d[1] & 0x7f);
                (
                    d[2..2 + k]
                        .iter()
                        .fold(0usize, |a, b| (a << 8) | usize::from(*b)),
                    2 + k,
                )
            };
            (tag, &d[ini..ini + len], &d[ini + len..])
        }
        let (_, seq, _) = tlv(der);
        let (_, n, resto) = tlv(seq);
        let (_, e, _) = tlv(resto);
        let tira = |v: &[u8]| {
            v.iter()
                .skip_while(|b| **b == 0)
                .copied()
                .collect::<Vec<_>>()
        };
        (tira(n), tira(e))
    }

    struct Emissor {
        par: RsaKeyPair,
        jwks: Jwks,
    }

    fn emissor() -> Emissor {
        let par = RsaKeyPair::generate(KeySize::Rsa2048).expect("chave RSA");
        let (n, e) = n_e(par.public_key().as_ref());
        let jwks = Jwks::from_json(
            &json!({"keys": [
                {"kid": "k1", "kty": "RSA", "alg": "RS256", "use": "sig", "n": b64(&n), "e": b64(&e)},
                {"kid": "enc", "kty": "RSA", "use": "enc", "n": b64(&n), "e": b64(&e)}
            ]})
            .to_string(),
        )
        .expect("jwks");
        Emissor { par, jwks }
    }

    fn token(em: &Emissor, header: &serde_json::Value, claims: &serde_json::Value) -> String {
        let entrada = format!(
            "{}.{}",
            b64(header.to_string().as_bytes()),
            b64(claims.to_string().as_bytes())
        );
        let mut sig = vec![0u8; em.par.public_modulus_len()];
        em.par
            .sign(
                &RSA_PKCS1_SHA256,
                &SystemRandom::new(),
                entrada.as_bytes(),
                &mut sig,
            )
            .expect("assinatura");
        format!("{entrada}.{}", b64(&sig))
    }

    fn validacao() -> Validation {
        Validation {
            issuer: "https://localhost:8443/realms/jequitiba".into(),
            audience: "jequitiba-core".into(),
            leeway_secs: 30,
            token_type: "Bearer".into(),
        }
    }

    fn claims() -> serde_json::Value {
        json!({
            "iss": "https://localhost:8443/realms/jequitiba",
            "aud": ["account", "jequitiba-core"],
            "exp": AGORA + 300, "iat": AGORA - 10, "nbf": AGORA - 10,
            "sub": "01940000-0000-7000-8000-0000000000a1",
            "tenant_id": "01940000-0000-7000-8000-00000000000a",
            "sid": "sessao-1",
            "typ": "Bearer"
        })
    }

    fn header() -> serde_json::Value {
        json!({"alg": "RS256", "typ": "JWT", "kid": "k1"})
    }

    #[test]
    fn adr_0001_token_valido_e_aceito() {
        let em = emissor();
        let c = verify(
            &token(&em, &header(), &claims()),
            &em.jwks,
            &validacao(),
            AGORA,
        )
        .expect("válido");
        assert_eq!(
            c.str("tenant_id"),
            Some("01940000-0000-7000-8000-00000000000a")
        );
    }

    #[test]
    fn adr_0001_alg_diferente_de_rs256_e_recusado() {
        let em = emissor();
        for alg in ["none", "HS256", "RS512", "ES256", "PS256"] {
            let t = token(&em, &json!({"alg": alg, "kid": "k1"}), &claims());
            assert!(
                matches!(
                    verify(&t, &em.jwks, &validacao(), AGORA),
                    Err(JwtError::Algorithm(_))
                ),
                "{alg}"
            );
        }
        // `none` sem assinatura também.
        let sem = format!(
            "{}.{}.",
            b64(br#"{"alg":"none"}"#),
            b64(claims().to_string().as_bytes())
        );
        assert!(matches!(
            verify(&sem, &em.jwks, &validacao(), AGORA),
            Err(JwtError::Algorithm(_))
        ));
    }

    #[test]
    fn adr_0001_assinatura_de_outra_chave_ou_alterada_e_recusada() {
        let em = emissor();
        let outro = emissor();
        let t = token(&outro, &header(), &claims());
        assert_eq!(
            verify(&t, &em.jwks, &validacao(), AGORA),
            Err(JwtError::Signature)
        );
        // Carga trocada depois de assinar (tenant forjado).
        let bom = token(&em, &header(), &claims());
        let mut forjada = claims();
        forjada["tenant_id"] = json!("01940000-0000-7000-8000-00000000000b");
        let partes: Vec<&str> = bom.split('.').collect();
        let t = format!(
            "{}.{}.{}",
            partes[0],
            b64(forjada.to_string().as_bytes()),
            partes[2]
        );
        assert_eq!(
            verify(&t, &em.jwks, &validacao(), AGORA),
            Err(JwtError::Signature)
        );
    }

    #[test]
    fn adr_0001_kid_desconhecido_ou_chave_de_cifra_e_recusado() {
        let em = emissor();
        for kid in ["k2", "enc"] {
            let t = token(&em, &json!({"alg": "RS256", "kid": kid}), &claims());
            assert_eq!(
                verify(&t, &em.jwks, &validacao(), AGORA),
                Err(JwtError::UnknownKey(format!("{kid:?}")))
            );
        }
    }

    #[test]
    fn adr_0001_validade_emissor_e_audiencia() {
        let em = emissor();
        let caso = |mudar: &dyn Fn(&mut serde_json::Value)| {
            let mut c = claims();
            mudar(&mut c);
            verify(&token(&em, &header(), &c), &em.jwks, &validacao(), AGORA)
        };
        assert_eq!(
            caso(&|c| c["exp"] = json!(AGORA - 31)),
            Err(JwtError::Expired)
        );
        assert!(
            caso(&|c| c["exp"] = json!(AGORA - 29)).is_ok(),
            "dentro da tolerância"
        );
        assert_eq!(
            caso(&|c| {
                c.as_object_mut().expect("obj").remove("exp");
            }),
            Err(JwtError::Claims("sem exp".into()))
        );
        assert_eq!(
            caso(&|c| c["nbf"] = json!(AGORA + 60)),
            Err(JwtError::NotYetValid)
        );
        assert_eq!(
            caso(&|c| c["iat"] = json!(AGORA + 60)),
            Err(JwtError::NotYetValid)
        );
        assert_eq!(
            caso(&|c| c["iss"] = json!("https://outro.invalid/realms/jequitiba")),
            Err(JwtError::Issuer)
        );
        assert_eq!(
            caso(&|c| c["aud"] = json!("account")),
            Err(JwtError::Audience)
        );
        assert!(
            caso(&|c| c["aud"] = json!("jequitiba-core")).is_ok(),
            "aud como texto"
        );
    }

    #[test]
    fn adr_0001_token_malformado_ou_grande_e_recusado() {
        let em = emissor();
        for t in ["", "a.b", "a.b.c.d", "!!.b.c", &"a".repeat(9000)] {
            assert!(
                matches!(
                    verify(t, &em.jwks, &validacao(), AGORA),
                    Err(JwtError::Malformed(_))
                ),
                "{}",
                &t[..t.len().min(20)]
            );
        }
        let crit = token(
            &em,
            &json!({"alg": "RS256", "kid": "k1", "crit": ["x"]}),
            &claims(),
        );
        assert!(matches!(
            verify(&crit, &em.jwks, &validacao(), AGORA),
            Err(JwtError::Malformed(_))
        ));
    }

    #[test]
    fn base64url_vetores_e_entradas_invalidas() {
        assert_eq!(base64url(""), Some(vec![]));
        assert_eq!(base64url("Zg"), Some(b"f".to_vec()));
        assert_eq!(base64url("Zm8"), Some(b"fo".to_vec()));
        assert_eq!(base64url("Zm9v"), Some(b"foo".to_vec()));
        assert_eq!(base64url("-_8"), Some(vec![0xfb, 0xff]));
        for ruim in ["Z", "Zh", "Zm9=", "Zm+v", "Zm/v"] {
            assert_eq!(base64url(ruim), None, "{ruim}");
        }
    }

    #[test]
    fn jwks_sem_chave_utilizavel_e_recusado() {
        assert!(Jwks::from_json("{}").is_err());
        assert!(Jwks::from_json(r#"{"keys": [{"kid":"x","kty":"EC","x":"a","y":"b"}]}"#).is_err());
        assert!(Jwks::from_json("não é json").is_err());
    }

    #[test]
    fn adr_0001_data_com_tipo_errado_e_recusada() {
        let em = emissor();
        for (campo, valor) in [
            ("nbf", json!(1.5)),
            ("nbf", json!(-1)),
            ("iat", json!("ontem")),
            ("exp", json!(1_800_000_300.5)),
        ] {
            let mut c = claims();
            c[campo] = valor;
            let t = token(&em, &header(), &c);
            assert!(
                matches!(
                    verify(&t, &em.jwks, &validacao(), AGORA),
                    Err(JwtError::Claims(_))
                ),
                "{campo}"
            );
        }
    }

    #[test]
    fn adr_0001_id_token_e_refresh_token_sao_recusados() {
        let em = emissor();
        for typ in [Some("ID"), Some("Refresh"), None] {
            let mut c = claims();
            match typ {
                Some(t) => c["typ"] = json!(t),
                None => {
                    c.as_object_mut().expect("obj").remove("typ");
                }
            }
            let t = token(&em, &header(), &c);
            assert_eq!(
                verify(&t, &em.jwks, &validacao(), AGORA),
                Err(JwtError::TokenType),
                "{typ:?}"
            );
        }
    }

    #[test]
    fn adr_0001_chave_invalida_no_jwks_e_ignorada_sem_derrubar_as_outras() {
        let em = emissor();
        let par = &em.par;
        let (n, e) = n_e(par.public_key().as_ref());
        let jwks = Jwks::from_json(
            &json!({"keys": [
                {"kid": "ruim", "kty": "RSA", "n": "+++", "e": "AQAB"},
                {"kid": "k1", "kty": "RSA", "alg": "RS256", "n": b64(&n), "e": b64(&e)}
            ]})
            .to_string(),
        )
        .expect("jwks com uma chave boa");
        assert!(
            verify(
                &token(&em, &header(), &claims()),
                &jwks,
                &validacao(),
                AGORA
            )
            .is_ok()
        );
        assert!(
            Jwks::from_json(r#"{"keys":[{"kid":"ruim","kty":"RSA","n":"+","e":"AQAB"}]}"#).is_err()
        );
    }

    #[test]
    fn adr_0043_kid_e_alg_do_cliente_saem_curtos_e_escapados() {
        let em = emissor();
        let kid = format!("a\nb\u{1b}[31m{}", "x".repeat(500));
        let t = token(&em, &json!({"alg": "RS256", "kid": kid}), &claims());
        let Err(JwtError::UnknownKey(m)) = verify(&t, &em.jwks, &validacao(), AGORA) else {
            panic!("esperava UnknownKey");
        };
        assert!(
            m.len() < 100 && !m.contains('\n') && !m.contains('\u{1b}'),
            "{m}"
        );
    }
}
