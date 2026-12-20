# ADR 0036 · Manifesto único por pacote com permissões declaradas

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Alterado pelo ADR 0048** (19/12/2026): o alcance passa a incluir o manifesto `jequitiba.pacote/v2`.
- **Relacionados:** ADRs 0035, 0037 e 0048; seção 19.

## Contexto

O órgão decide com informação; o limite de sigilo não depende de cada publicador acertar

## Decisão

Manifesto único por pacote (`jequitiba.pacote/v1`; alcance alterado pelo ADR 0048, que acrescenta o v2) com permissões declaradas e motivo, aprovado pelo órgão; nada `confidential` ou `reserved` vai a extensões

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0036 na seção 10 e as seções que a citam.
- Alterado pelo ADR 0048 (19/12/2026): o alcance passa a incluir o manifesto `jequitiba.pacote/v2`.

## Alternativas descartadas

Permissões implícitas por tipo de extensão; aprovação só pelo operador
