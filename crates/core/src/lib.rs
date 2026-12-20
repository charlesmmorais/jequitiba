//! Núcleo do Jequitibá: monólito modular com os nove contextos delimitados
//! (documento de visão, seções 5 e 15; ADRs 0001 e 0022).
//!
//! Cada contexto tem as camadas `domain`, `app`, `infra`, `api` e `port`. Os contextos
//! só se chamam por `port` ou por eventos; o teste de arquitetura
//! (`crates/arch-tests`) falha o build se houver import proibido.

#![forbid(unsafe_code)]

pub mod ai;
pub mod docs;
pub mod org;
pub mod platform;
pub mod portal;
pub mod records;
pub mod search;
pub mod signing;
pub mod work;
