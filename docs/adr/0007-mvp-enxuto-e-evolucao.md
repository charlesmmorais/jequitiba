# ADR 0007 · MVP enxuto no PostgreSQL evoluindo para Temporal, OpenSearch e NATS

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0008 e 0009.

## Contexto

Reduz complexidade operacional inicial sem refatorar o núcleo quando os componentes de escala entrarem

## Decisão

MVP enxuto (Outbox, fila `SKIP LOCKED`, agendamentos e busca `UNLOGGED` no PostgreSQL) evoluindo para **Temporal**, **OpenSearch** e **NATS JetStream**

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0007 na seção 10 e as seções que a citam.

## Alternativas descartadas

Subir todos os clusters distribuídos no M0
