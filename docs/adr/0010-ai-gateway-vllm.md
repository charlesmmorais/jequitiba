# ADR 0010 · ai-gateway em Rust com vLLM em produção

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Elimina ambiguidade de linguagem; garante soberania, vazão previsível (*batching* contínuo), cotas e auditoria

## Decisão

`ai-gateway` em **Rust (Axum)** com **vLLM** em produção (Ollama só em dev local)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0010 na seção 10 e as seções que a citam.

## Alternativas descartadas

Chamar provedores direto do core; Ollama em produção
