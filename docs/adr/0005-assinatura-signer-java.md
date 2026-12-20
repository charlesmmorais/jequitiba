# ADR 0005 · Assinatura ICP-Brasil e validação em serviço Java isolado (DSS + veraPDF)

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0003; ADR 0044 (decisão 5).

## Contexto

Elimina risco jurídico usando bibliotecas maduras e auditadas para PAdES-LTV/LTA, CAdES, políticas DOC-ICP-15, OCSP/LCR, RFC 3161 e validação PDF/A; concentra a JVM em um só serviço

## Decisão

Assinatura ICP-Brasil e validação de documentos em serviço mínimo e isolado em **Java (DSS + veraPDF)**

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0005 na seção 10 e as seções que a citam.

## Alternativas descartadas

Implementar políticas ICP-Brasil do zero em Rust ou Python; dois serviços Java
