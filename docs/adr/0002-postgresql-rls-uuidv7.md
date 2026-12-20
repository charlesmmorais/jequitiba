# ADR 0002 · PostgreSQL com RLS e UUIDv7 como barreira de tenant

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0027; seção 11; RNF-01.

## Contexto

Defesa no próprio banco independente de erro na aplicação; suporta `JSONB`, `ltree` e `audit_ledger` particionado; `uuidv7()` nativo a partir da versão 18 (ADR 0027)

## Decisão

PostgreSQL com RLS e `UUIDv7` como barreira de tenant

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0002 na seção 10 e as seções que a citam.

## Alternativas descartadas

Filtro só na aplicação; banco separado obrigatório para todos
