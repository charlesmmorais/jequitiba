# ADR 0027 · PostgreSQL 18 como linha de base

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0002; V-22.

## Contexto

O 18 está disponível como serviço gerenciado (ao menos RDS e Azure confirmados) e traz `uuidv7()` nativo; o 19 saiu em 19/11/2026 e ainda não tem histórico em produção

## Decisão

PostgreSQL 18 como linha de base; 19 somente depois de suportado pelos serviços gerenciados das três nuvens e validado na matriz

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0027 na seção 10 e as seções que a citam.

## Alternativas descartadas

Ficar no 17 (sem `uuidv7()` nativo); adotar o 19 de imediato
