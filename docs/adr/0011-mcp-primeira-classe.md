# ADR 0011 · MCP como interface de primeira classe em Rust

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Assistentes externos agem com as permissões da pessoa, sem atalhos; o órgão decide quais clientes de IA podem se conectar

## Decisão

MCP como interface de primeira classe em Rust (`rmcp`), sobre a mesma API e autorização; especificação MCP fixada na revisão 2026-07-28 e atualizada por ADR; clientes MCP permitidos por lista do órgão

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0011 na seção 10 e as seções que a citam.

## Alternativas descartadas

MCP com credenciais administrativas; aceitar qualquer cliente registrado dinamicamente
