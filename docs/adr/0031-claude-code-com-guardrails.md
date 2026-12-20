# ADR 0031 · Desenvolvimento e manutenção por Claude Code com guardrails verificáveis

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Alterado pelo ADR 0041** e seus adendos (19/12/2026): o agente faz merge de pull request sem caminho crítico e com verificações verdes; o merge com caminho crítico é do revisor, pelo GitHub.
- **Relacionados:** ADR 0041; seção 15.

## Contexto

O agente produz a maior parte do código; a segurança não pode depender de ele lembrar das regras. Regras que importam viram verificação automática ou bloqueio de merge

## Decisão

Desenvolvimento e manutenção por Claude Code com guardrails verificáveis (seção 15; alterado pelo ADR 0041 e seus adendos, que dão ao agente merge de pull request sem caminho crítico): instruções em `CLAUDE.md`, permissões negadas a segredos e produção, ganchos que rodam as verificações, revisão humana obrigatória em caminhos críticos

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0031 na seção 10 e as seções que a citam.
- Alterado pelo ADR 0041 e seus adendos (19/12/2026): o agente faz merge de pull request sem caminho crítico e com verificações verdes; o merge com caminho crítico é do revisor, pelo GitHub.

## Alternativas descartadas

Confiar só em instruções em texto; dar ao agente permissão de merge ou de produção
