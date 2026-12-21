//! Adaptadores da porta `ObjectStore` (ADR 0024) e o teste de contrato comum a todos.

/// Teste de contrato: só com a feature `contrato`, ligada nos testes (operações que a
/// aplicação nunca faz, como apagar versão e pedir *bypass*).
#[cfg(feature = "contrato")]
pub mod contract;
pub mod s3;
pub mod sigv4;
mod xml;
