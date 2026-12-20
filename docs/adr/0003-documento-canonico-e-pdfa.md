# ADR 0003 · Documento canônico em JSON e PDF/A-3a pelo render-worker com Typst

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0005.

## Contexto

Typst 0.14 gera PDF marcado por padrão e suporta PDF/A-3a; PDF/A-3 permite anexar o JSON canônico; validação dupla garante que a assinatura PAdES não quebra a conformidade. O veraPDF é Java, por isso roda no único serviço JVM (`signer`)

## Decisão

Documento canônico em JSON estruturado (ProseMirror/AST) + **`render-worker` Rust com Typst 0.14+ gerando PDF/A-3a** (marcado + JSON anexado) + validação `veraPDF` no `signer` (antes e depois do DSS) + HTML semântico na tela

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0003 na seção 10 e as seções que a citam.

## Alternativas descartadas

HTML livre (SEI); Chromium headless; rodar Typst dentro do processo do `core`; embutir uma JVM no `render-worker`
