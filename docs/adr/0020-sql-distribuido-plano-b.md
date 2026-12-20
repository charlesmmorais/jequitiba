# ADR 0020 · SQL distribuído apenas como plano B

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Arquitetura em células limita o volume por banco

## Decisão

SQL distribuído (YugabyteDB/CockroachDB) apenas como plano B

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0020 na seção 10 e as seções que a citam.

## Alternativas descartadas

SQL distribuído desde o início
