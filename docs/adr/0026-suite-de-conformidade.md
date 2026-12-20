# ADR 0026 · Suíte de conformidade obrigatória por instalação

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Alterado pelo ADR 0044** (19/12/2026): acrescenta o item 11 (troca de chaves híbrida em toda conexão interna, com exceções registradas).
- **Relacionados:** ADRs 0023, 0024 e 0044; RNF-24.

## Contexto

Na tabela da seção 10, a coluna "Por quê" desta linha detalha a própria decisão; o detalhe foi reproduzido na decisão abaixo, sem mudança.

## Decisão

Suíte de conformidade obrigatória por instalação: Nenhuma instalação entra em produção sem passar em teste automatizado único que valida: (1) isolamento entre órgãos e RLS; (2) mTLS e rejeição de cabeçalho forjado; (3) `doc-workers` sem rede externa nem acesso ao banco; (4) cripto-eliminação com restauração de backup; (5) região no Brasil; (6) PDF/A-3a válido no veraPDF antes e depois da assinatura; (7) nenhuma replicação ou backup para fora do Brasil (RNF-25); (8) retenção por objeto e retenção legal no backend de objetos; (9) restauração completa (dados + objetos + cofre) em ambiente limpo; (10) bloqueio de dados restritos em perfil de nuvem estrangeira enquanto P-02 estiver aberta; (11) troca de chaves híbrida em toda conexão interna, com exceções registradas (ADR 0044)

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0026 na seção 10 e as seções que a citam.
- Alterado pelo ADR 0044 (19/12/2026): acrescenta o item 11 (troca de chaves híbrida em toda conexão interna, com exceções registradas).

## Alternativas descartadas

Confiar em testes locais ou manuais por ambiente
