# ADR 0004 · Coedição com Yjs e yrs em Rust

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Elimina runtime Node.js da produção e garante que nenhuma edição de minuta se perca nem vaze em backups após eliminação

## Decisão

Coedição com Yjs + **`yrs` em Rust** (persistência durável cifrada no PostgreSQL; Valkey apenas pub/sub)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0004 na seção 10 e as seções que a citam.

## Alternativas descartadas

Hocuspocus/Node.js; OT próprio
