# ADR 0001 · Núcleo em Rust (Axum) e borda Envoy com defesa dupla

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0006, 0040 e 0044; seção 11.

## Contexto

Alinhamento nativo com Cedar, `yrs`, Typst, SDK MCP e Temporal; impede *header spoofing* interno mesmo em movimentação lateral

## Decisão

Núcleo em **Rust (Axum)** como monólito modular e borda em **Envoy** com defesa dupla (mTLS SPIFFE + validação JWT no `core`)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0001 na seção 10 e as seções que a citam.

## Alternativas descartadas

Microsserviços desde o Dia 1; Go no núcleo; confiar apenas em cabeçalhos do proxy
