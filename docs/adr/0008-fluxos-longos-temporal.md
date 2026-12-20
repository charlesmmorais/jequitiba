# ADR 0008 · Fluxos longos com agendamentos transacionais e depois Temporal

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Prazos, desclassificação LAI e destinação (5–20 anos) sobrevivem a falhas e reinícios; o histórico do Temporal não pode guardar conteúdo, senão escapa da cripto-eliminação

## Decisão

Fluxos longos com tabela de agendamentos transacional (M2–M4) → **Temporal** com SDK Rust (GA desde setembro de 2026) no M5; payloads só com identificadores

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0008 na seção 10 e as seções que a citam.

## Alternativas descartadas

Jobs em cron; máquina de estados caseira; payloads com conteúdo cifrado pelo *codec* do Temporal (complexidade sem ganho)
