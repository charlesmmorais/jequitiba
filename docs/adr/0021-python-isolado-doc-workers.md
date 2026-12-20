# ADR 0021 · Python isolado nos doc-workers atrás do despachante Rust

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Ecossistema imbatível em visão computacional e NLP jurídico em português com superfície de ataque confinada

## Decisão

**Python isolado** (`doc-workers`) atrás do despachante `workers` (Rust via gRPC mTLS), sem acesso ao banco nem saída de rede

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0021 na seção 10 e as seções que a citam.

## Alternativas descartadas

Dar acesso ao PostgreSQL aos workers Python; implementar OCR/NER em Rust
