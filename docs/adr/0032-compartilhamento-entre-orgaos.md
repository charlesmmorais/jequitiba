# ADR 0032 · Compartilhamento entre órgãos sem recifrar dentro da célula

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0014.

## Contexto

Na mesma célula, o `AccessGrant` libera leitura por RLS e Cedar e a revogação tem efeito imediato, porque o conteúdo nunca saiu do controle da célula: recifrar não acrescenta proteção. Entre células e instalações próprias, o envio é um pacote com DEKs recifradas para a KEK do destinatário; a revogação impede envios futuros, mas **não apaga** a cópia já entregue — o remetente é avisado disso antes de enviar

## Decisão

Compartilhamento entre órgãos sem recifrar dentro da célula; por pacote entre células

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0032 na seção 10 e as seções que a citam.

## Alternativas descartadas

Recifrar para o destinatário também dentro da célula (custo sem ganho); prometer revogação de cópia já entregue
