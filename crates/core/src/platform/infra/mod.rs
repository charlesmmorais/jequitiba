//! Camada `infra` do contexto `platform`. Adaptadores do contexto: banco, filas e clientes externos.

pub mod denylist;
pub mod https;
pub mod jwks;
pub mod object_store;
pub mod tenancy;
pub mod valkey;
