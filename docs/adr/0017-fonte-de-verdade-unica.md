# ADR 0017 · Fonte de verdade única e Valkey efêmero

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0004.

## Contexto

Evita perda de dados e permissões obsoletas (*stale*) após cassação de sigilo

## Decisão

Fonte de verdade única (PostgreSQL e armazenamento de objetos); Valkey estritamente efêmero

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0017 na seção 10 e as seções que a citam.

## Alternativas descartadas

Persistência poliglota com múltiplas fontes de verdade
