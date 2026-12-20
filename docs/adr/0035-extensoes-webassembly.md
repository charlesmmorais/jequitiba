# ADR 0035 · Extensões de lógica em WebAssembly no ext-runner

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0036 a 0039; seção 19.

## Contexto

Isolamento por capacidades: o componente só recebe o que o host oferece; serviço separado acrescenta uma barreira de processo e rede caso o sandbox falhe; Rust é a linguagem do runtime e do núcleo. Linha de base WASI 0.3 (lançado em 11/06/2026)

## Decisão

Extensões de lógica em WebAssembly (Component Model, Wasmtime, interfaces WIT) num serviço `ext-runner` separado do `core`

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0035 na seção 10 e as seções que a citam.

## Alternativas descartadas

Plugins nativos carregados no processo do `core`; scripts embarcados (Lua, JavaScript); microsserviços de terceiros dentro da célula
