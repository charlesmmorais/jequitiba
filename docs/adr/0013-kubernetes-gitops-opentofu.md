# ADR 0013 · Kubernetes com GitOps e OpenTofu por perfil de implantação

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

Mesmo empacotamento para nuvem soberana nacional, nuvens públicas e instalação própria *air-gapped*

## Decisão

Kubernetes com GitOps (Argo CD) e OpenTofu, com os perfis de implantação da seção 9

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0013 na seção 10 e as seções que a citam.

## Alternativas descartadas

Implantação manual (SEI); um empacotamento por ambiente
