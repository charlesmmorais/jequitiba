# ADR 0029 · Auditoria em duas etapas com sequenciador assíncrono

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0042, 0043 e 0044; P-13.

## Contexto

Encadear o hash dentro da transação serializa todas as escritas do órgão num único ponto e não sustenta 2 mil requisições por segundo; a integridade continua verificável e ancorada

## Decisão

Auditoria em duas etapas: `AuditEvent` gravado na transação da mutação, sem hash; sequenciador assíncrono atribui ordem, calcula a cadeia de hash por tenant e a árvore de Merkle, com atraso máximo de 5 s

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0029 na seção 10 e as seções que a citam.

## Alternativas descartadas

Cadeia de hash síncrona por tenant; auditoria sem encadeamento
