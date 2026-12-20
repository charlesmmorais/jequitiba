# ADR 0009 · Busca em duas fases: Full-Text UNLOGGED e OpenSearch híbrido

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Garante usabilidade desde o M2 sem vazar texto eliminado para WAL/backups; aceita reconstrução assíncrona após failover (testado no M10)

## Decisão

Busca em duas fases: Full-Text PostgreSQL em tabela `UNLOGGED` (`unaccent`/PT-BR) no M2–M5 (modo degradado + reconstrução após failover) → **OpenSearch híbrido** (fora de backups longos) no M6

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0009 na seção 10 e as seções que a citam.

## Alternativas descartadas

Deixar o sistema sem busca até M6; índice `tsvector` logado no WAL
