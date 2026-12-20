# ADR 0037 · Pacotes de conteúdo declarativos com camada local

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Complementado pelo ADR 0048** (19/12/2026): definições de fluxo no manifesto v2 (`contents.process_definitions`).
- **Relacionados:** ADRs 0036 e 0048; seção 19.

## Contexto

Compartilha processos de trabalho sem código e sem fork; o órgão adapta sem perder atualizações; o próprio Jequitibá usa o formato desde o M3

## Decisão

Pacotes de conteúdo declarativos (YAML, JSON Schema, Markdown restrito) com camada local e atualização em três vias; chaves em inglês, textos em português

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0037 na seção 10 e as seções que a citam.
- Complementado pelo ADR 0048 (19/12/2026): definições de fluxo no manifesto v2 (`contents.process_definitions`).

## Alternativas descartadas

Exportar e importar configuração bruta entre órgãos; linguagem de modelos com lógica (Handlebars completo, Jinja)
