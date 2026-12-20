# ADR 0006 · Autorização com Cedar in-process

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0001; seção 11.

## Contexto

Políticas legíveis, formalmente verificáveis e sem salto de rede; decisão única para UI, Mobile, API e MCP

## Decisão

Autorização com **Cedar** *in-process* no núcleo Rust

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0006 na seção 10 e as seções que a citam.

## Alternativas descartadas

Regras espalhadas no código; OPA
