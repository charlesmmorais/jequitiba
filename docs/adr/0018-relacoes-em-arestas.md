# ADR 0018 · Relações em tabelas de arestas no PostgreSQL

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Habilita navegação e GraphRAG sem banco novo no início; permissão sempre no Cedar

## Decisão

Relações em tabelas de arestas no PostgreSQL; grafo derivado depois

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0018 na seção 10 e as seções que a citam.

## Alternativas descartadas

Banco de grafos como fonte de verdade
