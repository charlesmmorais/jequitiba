# ADR 0014 · Criptografia de envelope com OpenBao + HSM e chaves de coorte

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0028 e 0032; seção 11.

## Contexto

Garante *Crypto-Shredding* real mesmo em backups históricos e WAL do PostgreSQL, respeitando prazos baseados em eventos e protegendo guarda permanente contra destruição acidental

## Decisão

Criptografia de envelope com OpenBao + HSM usando **Chaves de Coorte (`pending_event`, anual por classe e `permanent` protegida por política OpenBao + quórum)** cobrindo binários e todos os derivados persistidos (`yrs`, versões, OCR, resumos)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0014 na seção 10 e as seções que a citam.

## Alternativas descartadas

Cifrar apenas o binário S3 deixando texto claro no PostgreSQL; apagar apenas linha de DEK
