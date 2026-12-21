//! Aplica as regras de arquitetura ao repositório (seção 15; ADRs 0022 e 0044).
//! Qualquer violação falha o teste e, com ele, `make check` e a pipeline.

use std::fs;
use std::path::{Path, PathBuf};

use jequitiba_arch_tests::{
    CONTEXTS, LAYERS, check_context_boundaries, check_crypto_crate_allowlist,
    check_crypto_dependencies, check_crypto_paths, check_domain_purity,
    check_no_module_indirection, check_no_own_proc_macro, check_port_docs,
    check_tenant_context_only_in_tenancy, workspace_renames,
};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("raiz do repositório")
}

fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path
                .file_name()
                .is_some_and(|n| n == "target" || n == "node_modules")
            {
                continue;
            }
            files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

fn rel(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .expect("caminho dentro da base")
        .to_string_lossy()
        .replace('\\', "/")
}

fn crate_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = fs::read_dir(root.join("crates"))
        .expect("crates/")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("Cargo.toml").exists())
        .collect();
    dirs.sort();
    dirs
}

fn assert_clean(errors: &[String]) {
    assert!(errors.is_empty(), "violações:\n{}", errors.join("\n"));
}

#[test]
fn secao_15_core_tem_os_nove_contextos_com_as_cinco_camadas() {
    let src = repo_root().join("crates/core/src");
    let mut errors = Vec::new();
    for ctx in CONTEXTS {
        for layer in LAYERS {
            let file = src.join(ctx).join(layer).join("mod.rs");
            if !file.exists() {
                errors.push(format!("falta crates/core/src/{ctx}/{layer}/mod.rs"));
            }
        }
    }
    let lib = fs::read_to_string(src.join("lib.rs")).expect("lib.rs");
    if !lib.contains("#![forbid(unsafe_code)]") {
        errors.push("crates/core/src/lib.rs: falta #![forbid(unsafe_code)] (ADR 0022)".into());
    }
    assert_clean(&errors);
}

#[test]
fn secao_15_imports_entre_contextos_e_pureza_da_domain() {
    let src = repo_root().join("crates/core/src");
    let mut all = Vec::new();
    files(&src, "rs", &mut all);
    assert_ne!(all.len(), 0, "nenhum fonte em crates/core/src");
    let mut errors = Vec::new();
    for file in all {
        let r = rel(&file, &src);
        let text = fs::read_to_string(&file).expect("leitura");
        errors.extend(check_context_boundaries(&r, &text));
        errors.extend(check_domain_purity(&r, &text));
        errors.extend(check_port_docs(&r, &text));
        errors.extend(check_no_module_indirection(&r, &text));
        errors.extend(check_tenant_context_only_in_tenancy(&r, &text));
    }
    assert_clean(&errors);
}

#[test]
fn adr_0022_sem_proc_macros_proprias() {
    let root = repo_root();
    let mut errors = Vec::new();
    for dir in crate_dirs(&root) {
        let toml = dir.join("Cargo.toml");
        errors.extend(check_no_own_proc_macro(
            &rel(&toml, &root),
            &fs::read_to_string(&toml).expect("Cargo.toml"),
        ));
        let mut srcs = Vec::new();
        files(&dir, "rs", &mut srcs);
        for f in srcs {
            errors.extend(check_no_own_proc_macro(
                &rel(&f, &root),
                &fs::read_to_string(&f).expect("leitura"),
            ));
        }
    }
    assert_clean(&errors);
}

#[test]
fn adr_0044_primitivas_criptograficas_so_em_crates_crypto() {
    let root = repo_root();
    let mut errors = Vec::new();
    let dirs = crate_dirs(&root);
    assert!(
        dirs.iter().any(|d| d.ends_with("crypto")),
        "crates/crypto ausente"
    );
    let renames =
        workspace_renames(&fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml"));
    let crypto_toml = root.join("crates/crypto/Cargo.toml");
    errors.extend(check_crypto_crate_allowlist(
        &rel(&crypto_toml, &root),
        &fs::read_to_string(&crypto_toml).expect("Cargo.toml"),
        &renames,
    ));
    for dir in dirs.iter().filter(|d| !d.ends_with("crypto")) {
        let toml = dir.join("Cargo.toml");
        errors.extend(check_crypto_dependencies(
            &rel(&toml, &root),
            &fs::read_to_string(&toml).expect("Cargo.toml"),
            &renames,
        ));
        let mut srcs = Vec::new();
        files(dir, "rs", &mut srcs);
        for f in srcs {
            // O próprio crate de arquitetura cita os nomes nas listas e nos testes.
            if dir.ends_with("arch-tests") {
                continue;
            }
            errors.extend(check_crypto_paths(
                &rel(&f, &root),
                &fs::read_to_string(&f).expect("leitura"),
            ));
        }
    }
    assert_clean(&errors);
}

/// Features só de teste (`jequitiba-crypto/teste`, `jequitiba-core/contrato`) nunca no
/// build normal: expõem construtor de `VerifiedClaims` sem verificação e operações
/// destrutivas do contrato `ObjectStore`.
#[test]
fn adr_0044_features_de_teste_fora_do_build_normal() {
    let saida = std::process::Command::new(env!("CARGO"))
        .args([
            "tree",
            "--offline",
            "--locked",
            "--workspace",
            "-e",
            "normal,features",
            "--prefix",
            "none",
        ])
        .current_dir(repo_root())
        .output()
        .expect("cargo tree");
    assert!(
        saida.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let arvore = String::from_utf8_lossy(&saida.stdout);
    let proibidas: Vec<&str> = arvore
        .lines()
        .filter(|l| {
            l.contains("jequitiba-crypto feature \"teste\"")
                || l.contains("jequitiba-core feature \"contrato\"")
        })
        .collect();
    assert_eq!(
        proibidas,
        Vec::<&str>::new(),
        "feature de teste no build normal"
    );
    // Prova de que o filtro funciona: a árvore mostra features dos nossos crates.
    assert!(arvore.contains("jequitiba-crypto"), "{arvore}");
}
