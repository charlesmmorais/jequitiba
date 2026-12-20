# ADR 0025 · DR regional híbrido com mecanismo definido

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0028; RNF-25.

## Contexto

AWS (`sa-east-1`) e Google Cloud (`southamerica-east1`) têm só uma região no Brasil; serviços gerenciados não enviam WAL físico para fora; sem as chaves no site de DR a réplica é ilegível. No Azure, o DR usa Brazil Southeast (acesso restrito) e nunca a região par nos EUA

## Decisão

DR regional híbrido nas nuvens com apenas uma região no Brasil, com mecanismo definido (replicação lógica do banco, cópia de objetos com Object Lock no destino, snapshots do cofre + HSM no site de DR)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0025 na seção 10 e as seções que a citam.

## Alternativas descartadas

Travar o DR na mesma região; replicar para fora do Brasil; DR sem cópia do cofre
