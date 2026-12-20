# ADR 0038 · Painéis de terceiros em iframe isolado

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** seção 19.

## Contexto

Código de terceiro na tela sem acesso a tokens, cookies ou DOM do Jequitibá

## Decisão

Painéis de terceiros em iframe com `sandbox` sem `allow-same-origin`, domínio próprio e ponte `postMessage`; ações de efeito confirmadas fora do iframe

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0038 na seção 10 e as seções que a citam.

## Alternativas descartadas

Componentes de terceiros carregados no mesmo contexto da aplicação; micro-frontends com acesso direto à API
