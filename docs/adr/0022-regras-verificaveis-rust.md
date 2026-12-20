# ADR 0022 · Regras verificáveis de manutenibilidade do núcleo Rust em CI

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** seção 15.

## Contexto

Na tabela da seção 10, a coluna "Por quê" desta linha detalha a própria decisão; o detalhe foi reproduzido na decisão abaixo, sem mudança.

## Decisão

Regras verificáveis de manutenibilidade do núcleo Rust em CI: `#![forbid(unsafe_code)]` no `core`, `clippy::pedantic` bloqueando merge, proibição de *proc-macros* próprias em `domain`, padrão único de erros (`thiserror`) e `rustdoc` obrigatório em `port/`; plugins externos em qualquer linguagem via REST/gRPC/CloudEvents

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0022 na seção 10 e as seções que a citam.

## Alternativas descartadas

Diretrizes subjetivas não verificáveis em CI
