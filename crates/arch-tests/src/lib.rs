//! Regras de arquitetura do workspace, verificáveis em CI (documento de visão, seção 15;
//! ADRs 0022 e 0044).
//!
//! As funções daqui recebem o texto de um arquivo e devolvem as violações encontradas.
//! O teste `tests/architecture.rs` as aplica ao repositório; os testes de unidade
//! abaixo provam, com fontes sintéticas, que cada regra detecta a violação.
//!
//! Limitações conhecidas (a análise é léxica, sem compilar):
//! - caminhos absolutos de crates externos fora de `use` (por exemplo
//!   `#[derive(serde::Serialize)]`) não são conferidos na regra da `domain`; a lista de
//!   dependências do `core` passa por revisão humana e pelo `cargo deny`;
//! - macros que geram caminhos não são expandidas.

use std::collections::BTreeSet;

/// Os nove contextos delimitados (seção 5).
pub const CONTEXTS: [&str; 9] = [
    "platform", "org", "work", "docs", "signing", "records", "portal", "search", "ai",
];

/// Camadas de cada contexto (seção 15).
pub const LAYERS: [&str; 5] = ["domain", "app", "infra", "api", "port"];

/// Crates externos que a camada `domain` pode usar.
pub const DOMAIN_ALLOWED_EXTERNAL: [&str; 4] = ["std", "core", "alloc", "thiserror"];

/// Bibliotecas criptográficas que só `crates/crypto` pode usar (ADR 0044). É uma lista
/// de proibição, portanto aberta: a lista de permissão de `crates/crypto`
/// ([`CRYPTO_CRATE_ALLOWED`]) e a revisão de dependências novas (regra 3 da seção 15)
/// completam a defesa.
pub const CRYPTO_CRATES: &[&str] = &[
    "ring",
    "aws-lc-rs",
    "aws-lc-sys",
    "aws-lc-fips-sys",
    "openssl",
    "openssl-sys",
    "boring",
    "boring-sys",
    "rustls",
    "tokio-rustls",
    "hyper-rustls",
    "native-tls",
    "webpki",
    "sha1",
    "sha2",
    "sha3",
    "md-5",
    "md5",
    "md4",
    "ripemd",
    "blake2",
    "blake3",
    "digest",
    "crypto-common",
    "hmac",
    "hkdf",
    "pbkdf2",
    "argon2",
    "scrypt",
    "bcrypt",
    "aes",
    "aes-gcm",
    "aes-gcm-siv",
    "aes-siv",
    "aead",
    "cipher",
    "poly1305",
    "chacha20",
    "chacha20poly1305",
    "ed25519",
    "ed25519-dalek",
    "x25519-dalek",
    "curve25519-dalek",
    "p256",
    "p384",
    "p521",
    "k256",
    "ecdsa",
    "elliptic-curve",
    "crypto-bigint",
    "signature",
    "rsa",
    "dsa",
    "ml-kem",
    "ml-dsa",
    "slh-dsa",
    "pkcs1",
    "pkcs8",
    "pkcs12",
    "x509-cert",
    "x509-parser",
    "der-parser",
    "asn1-rs",
    "rcgen",
    "spki",
    "der",
    "sec1",
    "rand",
    "rand-core",
    "rand-chacha",
    "getrandom",
    "subtle",
    "sodiumoxide",
    "libsodium-sys",
    "orion",
    "jsonwebtoken",
    "josekit",
    "biscuit",
    "pgp",
    "sequoia-openpgp",
    "age",
    "cryptoki",
    "pkcs11",
];

/// Prefixos de nomes de crates criptográficos (famílias inteiras).
pub const CRYPTO_PREFIXES: &[&str] = &[
    "pqcrypto",
    "rustls-",
    "openssl-",
    "aws-lc-",
    "boring-",
    "ring-",
    "rustcrypto",
];

/// Dependências diretas que `crates/crypto` pode ter (ADR 0044 e V-36: só aws-lc-rs
/// como provedor). Acrescentar exige pull request revisado.
pub const CRYPTO_CRATE_ALLOWED: &[&str] = &[
    "thiserror",
    "aws-lc-rs",
    "rustls",
    "rustls-pki-types",
    "zeroize",
    // Leitura do ID SPIFFE no SAN URI do certificado (F06a; ADR 0040).
    "x509-parser",
    // JWKS e claims do JWT (F06b; ADR 0001).
    "serde_json",
    // Conexão TLS de cliente sobre TCP (F08: adaptador S3; ADR 0044).
    "tokio",
    "tokio-rustls",
];

/// Diz se o nome de crate (com hífen ou sublinhado) é biblioteca criptográfica.
#[must_use]
pub fn is_crypto_crate(name: &str) -> bool {
    let name = name.replace('_', "-");
    CRYPTO_CRATES.contains(&name.as_str()) || CRYPTO_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Troca comentários e literais de texto e caractere por espaços, mantendo as quebras
/// de linha, para que a análise léxica não confunda texto com código.
#[must_use]
pub fn strip_comments_and_strings(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let blank = |ch: char| if ch == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied();
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            let mut depth = 0usize;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(c[i]));
                    i += 1;
                }
            }
        } else if let Some(end) = raw_string_end(&c, i) {
            while i < end {
                out.push(blank(c[i]));
                i += 1;
            }
        } else if c[i] == '"' {
            out.push(' ');
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' {
                    out.push(' ');
                    i += 1;
                }
                if i < c.len() {
                    out.push(blank(c[i]));
                    i += 1;
                }
            }
            if i < c.len() {
                out.push(' ');
                i += 1;
            }
        } else if c[i] == '\'' {
            let len = char_literal_len(&c, i);
            for _ in 0..len {
                out.push(' ');
            }
            if len == 0 {
                out.push('\'');
                i += 1;
            } else {
                i += len;
            }
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Se em `i` começa um literal bruto (`r"…"`, `r#"…"#`, `br"…"`), devolve o índice
/// logo depois do fim dele.
fn raw_string_end(c: &[char], i: usize) -> Option<usize> {
    let prev_is_ident = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
    if prev_is_ident {
        return None;
    }
    let mut j = i;
    if c.get(j) == Some(&'b') {
        j += 1;
    }
    if c.get(j) != Some(&'r') {
        return None;
    }
    j += 1;
    let mut hashes = 0;
    while c.get(j) == Some(&'#') {
        hashes += 1;
        j += 1;
    }
    if c.get(j) != Some(&'"') {
        return None;
    }
    j += 1;
    while j < c.len() {
        if c[j] == '"' && (1..=hashes).all(|k| c.get(j + k) == Some(&'#')) {
            return Some(j + 1 + hashes);
        }
        j += 1;
    }
    Some(c.len())
}

/// Tamanho do literal de caractere que começa em `i`, ou 0 se for um *lifetime*.
fn char_literal_len(c: &[char], i: usize) -> usize {
    match c.get(i + 1) {
        Some('\\') => {
            let mut j = i + 2;
            while j < c.len() && j < i + 12 {
                if c[j] == '\'' {
                    return j - i + 1;
                }
                j += 1;
            }
            0
        }
        Some(_) if c.get(i + 2) == Some(&'\'') => 3,
        _ => 0,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Sep,
    Open,
    Close,
    Comma,
    Star,
    Semi,
    Other,
}

/// Palavras reservadas que podem vir antes de um caminho com `::` na frente.
fn is_keyword(s: &str) -> bool {
    matches!(
        s,
        "use"
            | "pub"
            | "return"
            | "let"
            | "mut"
            | "ref"
            | "as"
            | "in"
            | "if"
            | "else"
            | "match"
            | "move"
            | "async"
            | "await"
            | "dyn"
            | "impl"
            | "for"
            | "while"
            | "where"
            | "const"
            | "static"
            | "type"
            | "unsafe"
            | "break"
            | "yield"
    )
}

fn tokenize(code: &str) -> Vec<Tok> {
    let c: Vec<char> = code.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_alphabetic() || ch == '_' {
            let start = i;
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            toks.push(Tok::Ident(c[start..i].iter().collect()));
            continue;
        }
        if ch == ':' && c.get(i + 1) == Some(&':') {
            toks.push(Tok::Sep);
            i += 2;
            continue;
        }
        if !ch.is_whitespace() {
            toks.push(match ch {
                '{' => Tok::Open,
                '}' => Tok::Close,
                ',' => Tok::Comma,
                '*' => Tok::Star,
                ';' => Tok::Semi,
                _ => Tok::Other,
            });
        }
        i += 1;
    }
    toks
}

/// Expande uma árvore de `use` (tokens até o `;`) em caminhos completos.
fn expand_use_tree(toks: &[Tok], prefix: &[String], out: &mut Vec<Vec<String>>) -> usize {
    let mut path = prefix.to_vec();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Tok::Ident(s) if s == "as" => {
                i += 2;
            }
            Tok::Ident(s) => {
                path.push(s.clone());
                i += 1;
            }
            Tok::Sep => i += 1,
            Tok::Star => {
                path.push("*".to_owned());
                i += 1;
            }
            Tok::Open => {
                i += 1;
                loop {
                    let used = expand_use_tree(&toks[i..], &path, out);
                    i += used;
                    match toks.get(i) {
                        Some(Tok::Comma) => i += 1,
                        Some(Tok::Close) => {
                            i += 1;
                            return i;
                        }
                        _ => return i,
                    }
                }
            }
            Tok::Comma | Tok::Close | Tok::Semi | Tok::Other => break,
        }
    }
    if path.len() > prefix.len() {
        out.push(path);
    }
    i
}

/// Caminhos citados no código: árvores de `use` expandidas e caminhos que começam por
/// `crate`, `self` ou `super` em qualquer lugar. Recebe código já sem comentários.
#[must_use]
pub fn referenced_paths(code: &str) -> Vec<Vec<String>> {
    let toks = tokenize(code);
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let is_use = matches!(&toks[i], Tok::Ident(s) if s == "use")
            && !matches!(i.checked_sub(1).and_then(|p| toks.get(p)), Some(Tok::Sep));
        if is_use {
            let end = toks[i..]
                .iter()
                .position(|t| *t == Tok::Semi)
                .map_or(toks.len(), |p| i + p);
            let mut tree = &toks[i + 1..end];
            if tree.first() == Some(&Tok::Sep) {
                tree = &tree[1..];
            }
            expand_use_tree(tree, &[], &mut out);
            i = end;
            continue;
        }
        let starts_relative = matches!(&toks[i], Tok::Ident(s) if s == "crate" || s == "self" || s == "super")
            && toks.get(i + 1) == Some(&Tok::Sep)
            && !matches!(i.checked_sub(1).and_then(|p| toks.get(p)), Some(Tok::Sep));
        if starts_relative {
            let mut path = Vec::new();
            let mut j = i;
            while let Some(Tok::Ident(s)) = toks.get(j) {
                path.push(s.clone());
                if toks.get(j + 1) == Some(&Tok::Sep) {
                    j += 2;
                } else {
                    j += 1;
                    break;
                }
            }
            out.push(path);
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

/// Caminho de módulo de um arquivo de `crates/core/src` (por exemplo
/// `platform/domain/mod.rs` → `["platform", "domain"]`).
#[must_use]
pub fn module_path(rel_to_src: &str) -> Vec<String> {
    let mut parts: Vec<String> = rel_to_src.split('/').map(str::to_owned).collect();
    let last = parts.pop().unwrap_or_default();
    let stem = last.trim_end_matches(".rs");
    if stem != "mod" && stem != "lib" && stem != "main" {
        parts.push(stem.to_owned());
    }
    parts
}

/// Resolve um caminho relativo (`crate`, `self`, `super`) para o caminho absoluto a
/// partir da raiz do crate. Devolve `None` para caminhos de crates externos.
#[must_use]
pub fn resolve(path: &[String], module: &[String]) -> Option<Vec<String>> {
    let first = path.first()?;
    match first.as_str() {
        "crate" => Some(path[1..].to_vec()),
        "self" | "super" => {
            let mut base = module.to_vec();
            let mut i = 0;
            while let Some(seg) = path.get(i) {
                match seg.as_str() {
                    "self" => {}
                    "super" => {
                        base.pop();
                    }
                    _ => break,
                }
                i += 1;
            }
            base.extend_from_slice(&path[i..]);
            Some(base)
        }
        _ => None,
    }
}

/// Regra da seção 15: um contexto só chama outro pela `port` dele.
#[must_use]
pub fn check_context_boundaries(rel_to_src: &str, src: &str) -> Vec<String> {
    let module = module_path(rel_to_src);
    let Some(own) = module.first() else {
        return Vec::new();
    };
    let mut errors = BTreeSet::new();
    for path in referenced_paths(&strip_comments_and_strings(src)) {
        let Some(abs) = resolve(&path, &module) else {
            continue;
        };
        let Some(target) = abs.first() else {
            continue;
        };
        if CONTEXTS.contains(&target.as_str())
            && target != own
            && abs.get(1).map(String::as_str) != Some("port")
        {
            errors.insert(format!(
                "{rel_to_src}: o contexto `{own}` usa `{}` fora da `port` de `{target}`",
                abs.join("::")
            ));
        }
    }
    errors.into_iter().collect()
}

/// Regra da seção 15: `domain` não importa nada de fora do contexto (nem de outras
/// camadas do próprio contexto) e só usa os crates externos de
/// [`DOMAIN_ALLOWED_EXTERNAL`].
#[must_use]
pub fn check_domain_purity(rel_to_src: &str, src: &str) -> Vec<String> {
    let module = module_path(rel_to_src);
    if module.get(1).map(String::as_str) != Some("domain") {
        return Vec::new();
    }
    let own = &module[..2];
    let code = strip_comments_and_strings(src);
    let mut errors = BTreeSet::new();
    if tokenize(&code)
        .windows(2)
        .any(|w| w == [Tok::Ident("extern".into()), Tok::Ident("crate".into())])
    {
        errors.insert(format!("{rel_to_src}: `extern crate` na camada `domain`"));
    }
    for path in referenced_paths(&code) {
        match resolve(&path, &module) {
            Some(abs) if !abs.starts_with(own) => {
                errors.insert(format!(
                    "{rel_to_src}: a `domain` de `{}` usa `crate::{}`",
                    own[0],
                    abs.join("::")
                ));
            }
            Some(_) => {}
            None => {
                let root = &path[0];
                if !DOMAIN_ALLOWED_EXTERNAL.contains(&root.as_str()) {
                    errors.insert(format!(
                        "{rel_to_src}: a `domain` usa o crate externo `{root}`, fora da lista permitida"
                    ));
                }
            }
        }
    }
    errors.into_iter().collect()
}

fn compact(code: &str) -> String {
    code.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Regra do ADR 0022: `rustdoc` obrigatório em `port/`. Toda `port/mod.rs` declara
/// `#![deny(missing_docs)]`, e nenhum arquivo de `port` relaxa o lint.
#[must_use]
pub fn check_port_docs(rel_to_src: &str, src: &str) -> Vec<String> {
    let module = module_path(rel_to_src);
    let mut errors = Vec::new();
    let code = compact(&strip_comments_and_strings(src));
    let relaxes = relaxes_missing_docs(&code);
    let in_port = module.get(1).map(String::as_str) == Some("port");
    if (in_port || module.is_empty()) && relaxes {
        errors.push(format!("{rel_to_src}: relaxa o lint `missing_docs`"));
    }
    let is_port_root = module.len() == 2 && in_port && rel_to_src.ends_with("port/mod.rs");
    if is_port_root
        && !code.contains("#![deny(missing_docs)]")
        && !code.contains("#![forbid(missing_docs)]")
    {
        errors.push(format!("{rel_to_src}: falta `#![deny(missing_docs)]`"));
    }
    errors
}

/// Diz se algum `allow`, `expect` ou `warn` cita `missing_docs` ou `warnings`, em
/// qualquer posição da lista. Recebe código compactado (sem espaços).
fn relaxes_missing_docs(code: &str) -> bool {
    ["allow(", "expect(", "warn("].iter().any(|attr| {
        code.match_indices(attr).any(|(i, _)| {
            let rest = &code[i + attr.len()..];
            let list = &rest[..rest.find(')').unwrap_or(rest.len())];
            list.split(',')
                .any(|l| l == "missing_docs" || l == "warnings" || l == "rustdoc::all")
        })
    })
}

/// Regra da seção 15: os módulos do `core` são declarados pelo caminho padrão. Não se
/// aceitam `#[path = …]` nem `include!`, que escapariam das regras acima.
#[must_use]
pub fn check_no_module_indirection(rel_to_src: &str, src: &str) -> Vec<String> {
    let code = compact(&strip_comments_and_strings(src));
    let mut errors = Vec::new();
    if code.contains("#[path=") {
        errors.push(format!(
            "{rel_to_src}: `#[path = …]` não é aceito no `core`"
        ));
    }
    if code.contains("include!(")
        || code.contains("include_str!(")
        || code.contains("include_bytes!(")
    {
        errors.push(format!("{rel_to_src}: `include!` não é aceito no `core`"));
    }
    errors
}

/// Arquivo único do `core` que pode fixar o contexto de órgão no banco.
pub const TENANCY_FILE: &str = "platform/infra/tenancy.rs";

/// Regra da seção 11, item 3: só `platform/infra/tenancy.rs` fixa ou lê o contexto de
/// órgão no banco. Em qualquer outro fonte do `core`, citar `set_config`,
/// `app.tenant_id`, `app.person_id` ou `row_security` (inclusive dentro de texto SQL)
/// reprova, porque um `set_config(..., false)` fora dali vazaria o contexto da sessão.
#[must_use]
pub fn check_tenant_context_only_in_tenancy(rel_to_src: &str, src: &str) -> Vec<String> {
    if rel_to_src == TENANCY_FILE {
        return Vec::new();
    }
    // Linhas de comentário (inclusive `///` e `//!`) não contam; texto SQL dentro de
    // literais conta.
    let texto: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase();
    [
        "set_config",
        "app.tenant_id",
        "app.person_id",
        "row_security",
    ]
    .iter()
    .filter(|p| texto.contains(*p))
    .map(|p| format!("{rel_to_src}: cita `{p}`; o contexto de órgão só se fixa em {TENANCY_FILE}"))
    .collect()
}

/// Regra do ADR 0022: nenhuma *proc-macro* própria. Nenhum crate do workspace se
/// declara `proc-macro`, e nenhum fonte define uma.
#[must_use]
pub fn check_no_own_proc_macro(file: &str, text: &str) -> Vec<String> {
    let is_rust = std::path::Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("rs"));
    let code = if is_rust {
        compact(&strip_comments_and_strings(text))
    } else {
        compact(text)
    };
    let found = if is_rust {
        code.contains("#[proc_macro")
    } else {
        code.contains("proc-macro=true") || code.contains("proc_macro=true")
    };
    if found {
        vec![format!(
            "{file}: define proc-macro própria (proibido pelo ADR 0022)"
        )]
    } else {
        Vec::new()
    }
}

/// Renomeações declaradas em `[workspace.dependencies]` do `Cargo.toml` da raiz:
/// pares (chave, nome real) para as entradas com `package = "…"`.
#[must_use]
pub fn workspace_renames(root_toml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut table = String::new();
    for raw in root_toml.lines() {
        let line = strip_toml_comment(raw);
        if line.starts_with('[') {
            line.trim_matches(|c| c == '[' || c == ']')
                .trim()
                .clone_into(&mut table);
            continue;
        }
        if table == "workspace.dependencies" {
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                if let Some(name) = key
                    .strip_suffix(".package")
                    .map(|k| k.trim().trim_matches('"'))
                {
                    if let Some(pkg) = quoted(value) {
                        out.push((name.to_owned(), pkg));
                    }
                } else if let Some(pkg) = package_in_inline_table(value) {
                    out.push((key.trim_matches('"').to_owned(), pkg));
                }
            }
        } else if let Some(name) = table.strip_prefix("workspace.dependencies.")
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "package"
            && let Some(pkg) = quoted(value)
        {
            out.push((name.trim_matches('"').to_owned(), pkg));
        }
    }
    out
}

fn strip_toml_comment(raw: &str) -> &str {
    raw.split('#').next().unwrap_or_default().trim()
}

fn quoted(value: &str) -> Option<String> {
    let v = value.trim().strip_prefix('"')?;
    Some(v[..v.find('"')?].to_owned())
}

fn package_in_inline_table(value: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('{')?;
    inner.split(',').find_map(|part| {
        let (k, v) = part.split_once('=')?;
        (k.trim() == "package").then(|| quoted(v)).flatten()
    })
}

/// Nomes dos crates de que um `Cargo.toml` depende, em qualquer tabela de
/// dependências (normal, de desenvolvimento, de build e por alvo). Inclui o nome real
/// quando há renomeação (`package = "…"` em tabela inline, em `[…dependencies.X]` ou
/// como `X.package`) e o nome real das entradas `X.workspace = true` renomeadas em
/// `[workspace.dependencies]` (`renames`, de [`workspace_renames`]). Ignora
/// `[workspace.dependencies]` do próprio arquivo.
#[must_use]
pub fn cargo_dependencies(toml: &str, renames: &[(String, String)]) -> Vec<String> {
    let mut deps = BTreeSet::new();
    let mut table = String::new();
    let add = |deps: &mut BTreeSet<String>, name: &str| {
        deps.insert(name.to_owned());
        for (k, real) in renames {
            if k == name {
                deps.insert(real.clone());
            }
        }
    };
    for raw in toml.lines() {
        let line = strip_toml_comment(raw);
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            line.trim_matches(|c| c == '[' || c == ']')
                .trim()
                .clone_into(&mut table);
            if let Some(name) = dependency_table_entry(&table) {
                add(&mut deps, &name);
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if is_dependency_table(&table) {
            let name = key.split('.').next().unwrap_or_default().trim_matches('"');
            add(&mut deps, name);
            if key.ends_with(".package")
                && let Some(pkg) = quoted(value)
            {
                deps.insert(pkg);
            }
            if let Some(pkg) = package_in_inline_table(value) {
                deps.insert(pkg);
            }
        } else if dependency_table_entry(&table).is_some()
            && key == "package"
            && let Some(pkg) = quoted(value)
        {
            deps.insert(pkg);
        }
    }
    deps.into_iter().collect()
}

fn is_dependency_table(t: &str) -> bool {
    let last = t.rsplit('.').next().unwrap_or_default();
    ["dependencies", "dev-dependencies", "build-dependencies"].contains(&last)
        && !t.starts_with("workspace.")
}

fn dependency_table_entry(t: &str) -> Option<String> {
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() < 2 || t.starts_with("workspace.") {
        return None;
    }
    let kind = parts[parts.len() - 2];
    ["dependencies", "dev-dependencies", "build-dependencies"]
        .contains(&kind)
        .then(|| parts[parts.len() - 1].trim_matches('"').to_owned())
}

/// Regra do ADR 0044: só `crates/crypto` depende de biblioteca criptográfica.
#[must_use]
pub fn check_crypto_dependencies(
    file: &str,
    toml: &str,
    renames: &[(String, String)],
) -> Vec<String> {
    cargo_dependencies(toml, renames)
        .into_iter()
        .filter(|d| is_crypto_crate(d))
        .map(|d| format!("{file}: depende de `{d}`; primitivas criptográficas só por `crates/crypto` (ADR 0044)"))
        .collect()
}

/// Regra do ADR 0044 dentro de `crates/crypto`: só as dependências de
/// [`CRYPTO_CRATE_ALLOWED`].
#[must_use]
pub fn check_crypto_crate_allowlist(
    file: &str,
    toml: &str,
    renames: &[(String, String)],
) -> Vec<String> {
    cargo_dependencies(toml, renames)
        .into_iter()
        .filter(|d| {
            let d = d.replace('_', "-");
            !CRYPTO_CRATE_ALLOWED
                .iter()
                .any(|a| a.replace('_', "-") == d)
        })
        .map(|d| {
            format!(
                "{file}: `crates/crypto` depende de `{d}`, fora da lista de permissão (ADR 0044)"
            )
        })
        .collect()
}

/// Regra do ADR 0044 no código: fora de `crates/crypto`, nenhum caminho começa por
/// um crate criptográfico.
#[must_use]
pub fn check_crypto_paths(file: &str, src: &str) -> Vec<String> {
    let code = strip_comments_and_strings(src);
    let mut errors = BTreeSet::new();
    let toks = tokenize(&code);
    for (i, t) in toks.iter().enumerate() {
        if let Tok::Ident(name) = t {
            // `::x::` com `::` na frente também conta: só um identificador antes do `::`
            // anterior faz de `x` um segmento do meio.
            let prev_is_segment = i >= 2
                && toks[i - 1] == Tok::Sep
                && matches!(&toks[i - 2], Tok::Ident(s) if !is_keyword(s));
            let starts_path = toks.get(i + 1) == Some(&Tok::Sep) && !prev_is_segment;
            if starts_path && is_crypto_crate(name) {
                errors.insert(format!("{file}: usa `{name}::`; primitivas criptográficas só por `crates/crypto` (ADR 0044)"));
            }
        }
    }
    errors.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_no_errors(errors: &[String]) {
        assert_eq!(errors, [] as [String; 0]);
    }

    #[test]
    fn remove_comentarios_e_textos() {
        let src = "let a = \"crate::org::domain\"; // crate::org::infra\n/* crate::x /* y */ */ let b = r#\"crate::z\"#; let c = 'x'; fn f<'a>() {}";
        let out = strip_comments_and_strings(src);
        assert!(!out.contains("crate::"), "{out}");
        assert!(out.contains("let b"));
        assert!(out.contains("<'a>"));
    }

    #[test]
    fn expande_arvores_de_use() {
        let paths = referenced_paths(
            "use crate::{org::port::Foo, work::{domain, app::Bar as B}}; use std::fmt;",
        );
        let joined: Vec<String> = paths.iter().map(|p| p.join("::")).collect();
        assert!(
            joined.contains(&"crate::org::port::Foo".to_owned()),
            "{joined:?}"
        );
        assert!(joined.contains(&"crate::work::domain".to_owned()));
        assert!(joined.contains(&"crate::work::app::Bar".to_owned()));
        assert!(joined.contains(&"std::fmt".to_owned()));
    }

    #[test]
    fn secao_15_contexto_so_chama_outro_pela_port() {
        let ok = "use crate::org::port::Lookup; use super::domain::X; fn f() { crate::platform::port::y(); }";
        assert_no_errors(&check_context_boundaries("work/app/mod.rs", ok));
        let mau = [
            "use crate::org::domain::Person;",
            "use crate::{org::infra::Repo};",
            "fn f() { crate::records::app::run(); }",
            "use super::super::super::org::domain::P;",
            "use crate::org;",
        ];
        for src in mau {
            assert_eq!(
                check_context_boundaries("work/app/sub.rs", src).len(),
                1,
                "{src}"
            );
        }
    }

    #[test]
    fn secao_15_domain_nao_importa_de_fora() {
        assert_no_errors(&check_domain_purity(
            "work/domain/mod.rs",
            "use self::case::Case; use std::fmt; use thiserror::Error;",
        ));
        let mau = [
            "use crate::work::infra::Repo;",
            "use crate::org::port::Lookup;",
            "use super::super::app::X;",
            "use sqlx::PgPool;",
            "extern crate alloc;",
        ];
        for src in mau {
            assert_eq!(
                check_domain_purity("work/domain/mod.rs", src).len(),
                1,
                "{src}"
            );
        }
        assert_no_errors(&check_domain_purity("work/app/mod.rs", "use sqlx::PgPool;"));
    }

    #[test]
    fn adr_0022_port_exige_rustdoc() {
        assert_no_errors(&check_port_docs(
            "org/port/mod.rs",
            "//! Doc.\n#![deny(missing_docs)]\n",
        ));
        assert_eq!(check_port_docs("org/port/mod.rs", "//! Doc.\n").len(), 1);
        assert_eq!(
            check_port_docs("org/port/mod.rs", "// #![deny(missing_docs)]\n").len(),
            1
        );
        assert_eq!(
            check_port_docs("org/port/x.rs", "#[allow(missing_docs)] pub fn f() {}").len(),
            1
        );
        assert_eq!(
            check_port_docs("lib.rs", "#![allow(missing_docs)]").len(),
            1
        );
    }

    #[test]
    fn adr_0022_sem_proc_macro_propria() {
        assert_eq!(
            check_no_own_proc_macro("x/Cargo.toml", "[lib]\nproc-macro = true\n").len(),
            1
        );
        assert_eq!(
            check_no_own_proc_macro("x/src/lib.rs", "#[proc_macro_derive(X)] pub fn x() {}").len(),
            1
        );
        assert_no_errors(&check_no_own_proc_macro(
            "x/src/lib.rs",
            "// #[proc_macro]\n#[derive(Debug)] struct A;",
        ));
    }

    #[test]
    fn le_dependencias_do_cargo_toml() {
        let toml = r#"
[package]
name = "x"
[dependencies]
serde = "1"
tokio.workspace = true
hash = { package = "sha2", version = "0.10" }
[dev-dependencies.ring]
version = "0.17"
[target.'cfg(unix)'.build-dependencies]
openssl-sys = "0.9"
[workspace.dependencies]
aws-lc-rs = "1"
"#;
        let deps = cargo_dependencies(toml, &[]);
        for d in ["serde", "tokio", "hash", "sha2", "ring", "openssl-sys"] {
            assert!(deps.contains(&d.to_owned()), "{d} em {deps:?}");
        }
        assert!(!deps.contains(&"aws-lc-rs".to_owned()));
    }

    #[test]
    fn adr_0044_cripto_so_no_crate_crypto() {
        assert_eq!(
            check_crypto_dependencies(
                "c/Cargo.toml",
                "[dependencies]\nsha2 = \"0.10\"\nrustls = \"0.23\"\n",
                &[]
            )
            .len(),
            2
        );
        assert_no_errors(&check_crypto_dependencies(
            "c/Cargo.toml",
            "[dependencies]\njequitiba-crypto.workspace = true\n",
            &[],
        ));
        assert_eq!(
            check_crypto_paths("c/src/lib.rs", "fn f() { let d = sha2::Sha256::new(); }").len(),
            1
        );
        assert_eq!(
            check_crypto_paths("c/src/lib.rs", "use aws_lc_rs::digest;").len(),
            1
        );
        assert_no_errors(&check_crypto_paths(
            "c/src/lib.rs",
            "// ring::x\nuse jequitiba_crypto::Algorithm;",
        ));
        assert_eq!(
            check_crypto_paths(
                "c/src/lib.rs",
                "use ::ring::digest; fn f() { ::sha2::x(); }"
            )
            .len(),
            2
        );
        assert_no_errors(&check_crypto_paths(
            "c/src/lib.rs",
            "fn f() { a::rand::x(); }",
        ));
        assert!(is_crypto_crate("pqcrypto-mlkem"));
        assert!(is_crypto_crate("rand_core"));
        assert!(!is_crypto_crate("serde"));
    }

    #[test]
    fn adr_0044_renomear_dependencia_nao_escapa() {
        let casos = [
            "[dependencies.h]\npackage = \"sha2\"\nversion = \"0.10\"\n",
            "[dependencies]\nh.package = \"sha2\"\nh.version = \"0.10\"\n",
            "[dependencies]\nh = { version = \"0.10\", package = \"sha2\" }\n",
        ];
        for toml in casos {
            assert_eq!(
                check_crypto_dependencies("c/Cargo.toml", toml, &[]).len(),
                1,
                "{toml}"
            );
        }
        let raiz = "[workspace.dependencies]\nh = { package = \"sha2\", version = \"0.10\" }\n[workspace.dependencies.k]\npackage = \"ring\"\n";
        let renames = workspace_renames(raiz);
        assert_eq!(renames.len(), 2);
        let membro = "[dependencies]\nh.workspace = true\nk = { workspace = true }\n";
        assert_eq!(
            check_crypto_dependencies("c/Cargo.toml", membro, &renames).len(),
            2
        );
        assert_no_errors(&check_crypto_dependencies(
            "c/Cargo.toml",
            "[dependencies]\nmy-package = \"1\"\n",
            &renames,
        ));
    }

    #[test]
    fn adr_0044_crates_crypto_so_com_dependencias_permitidas() {
        assert_no_errors(&check_crypto_crate_allowlist(
            "crates/crypto/Cargo.toml",
            "[dependencies]\nthiserror.workspace = true\naws-lc-rs = \"1\"\nserde_json.workspace = true\n",
            &[],
        ));
        assert_eq!(
            check_crypto_crate_allowlist(
                "crates/crypto/Cargo.toml",
                "[dependencies]\nsha2 = \"0.10\"\nboring = \"4\"\n",
                &[]
            )
            .len(),
            2
        );
    }

    #[test]
    fn adr_0022_port_nao_relaxa_missing_docs_em_lista() {
        for src in [
            "#![allow(unused, missing_docs)]",
            "#![allow(warnings)]",
            "#[expect(dead_code,missing_docs)] fn f(){}",
        ] {
            assert_eq!(check_port_docs("org/port/x.rs", src).len(), 1, "{src}");
        }
        assert_no_errors(&check_port_docs(
            "org/port/x.rs",
            "#[allow(dead_code)] fn f() {}",
        ));
    }

    #[test]
    fn secao_15_core_sem_path_nem_include() {
        assert_eq!(
            check_no_module_indirection(
                "work/app/mod.rs",
                "#[path = \"../../org/domain/mod.rs\"] mod x;"
            )
            .len(),
            1
        );
        assert_eq!(
            check_no_module_indirection("work/app/mod.rs", "include!(\"x.rs\");").len(),
            1
        );
        assert_no_errors(&check_no_module_indirection(
            "work/app/mod.rs",
            "// include!(\"x\")\nmod y;",
        ));
    }

    #[test]
    fn secao_11_contexto_de_orgao_so_em_tenancy() {
        assert_no_errors(&check_tenant_context_only_in_tenancy(
            "platform/domain/x.rs",
            "//! Fixa `app.tenant_id` (ver tenancy).\n/// set_config local.\nfn f() {}",
        ));
        assert_no_errors(&check_tenant_context_only_in_tenancy(
            TENANCY_FILE,
            "sqlx::query(\"SELECT set_config('app.tenant_id', $1, true)\")",
        ));
        for src in [
            "sqlx::query(\"SELECT set_config('app.tenant_id', $1, false)\")",
            "let q = \"SET app.tenant_id = 'x'\";",
            "let q = \"SET row_security = off\";",
        ] {
            assert_ne!(
                check_tenant_context_only_in_tenancy("work/infra/repo.rs", src).len(),
                0,
                "{src}"
            );
        }
    }
}
