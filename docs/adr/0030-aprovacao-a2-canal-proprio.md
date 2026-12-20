# ADR 0030 · Aprovação de proposta A2 só em canal próprio do Jequitibá

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).

## Contexto

No modo formulário, a resposta passa pelo cliente de IA e o servidor não tem como saber se foi uma pessoa; o modo URL leva a pessoa a uma página do Jequitibá, fora do cliente

## Decisão

Aprovação de proposta A2 só em canal próprio do Jequitibá (web, app ou página aberta por elicitação MCP no modo URL); elicitação em formulário dentro do cliente de IA nunca vale como aprovação

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0030 na seção 10 e as seções que a citam.

## Alternativas descartadas

Aprovação por elicitação em formulário; aprovação implícita por nova mensagem ao assistente
