---
name: novo-adr
description: Cria um ADR novo do Jequitibá em docs/adr/ com o número certo e o formato contexto, decisão, consequências e alternativas. Use quando uma decisão técnica da seção 10 do documento de visão precisar mudar ou quando surgir decisão nova.
---

# Novo ADR

Decisão técnica só muda por ADR (seção 1, item 4). O ADR nasce **proposto** e só vale depois de aprovado pelo revisor humano. `docs/adr/` é caminho crítico (ADR 0041).

1. **Número:** liste `docs/adr/` e use o próximo livre, com quatro dígitos (`NNNN`). Confira também se nenhuma proposta aberta em `docs/propostas/` já reservou o número.
2. **Arquivo:** `docs/adr/NNNN-titulo-curto-em-portugues.md`, em minúsculas e com hífens.
3. **Estrutura:**

   ```markdown
   # ADR NNNN · Título

   - **Status:** proposto em DD/MM/AAAA. (Depois: aceito pelo revisor humano em DD/MM/AAAA.)
   - **Altera:** ADRs ou seções afetados (se houver).
   - **Relacionados:** ADRs, RF/RNF, verificações V-xx.

   ## Contexto
   ## Decisão
   ## Consequências
   ## Alternativas descartadas
   ```

4. **Fatos externos:** versão, recurso ou limite de terceiros citado no ADR precisa de linha em `docs/verificacao.md` com fonte oficial e data (seção 1, regra 8). Sem fonte, não entra.
5. **Documento de visão:** acrescente a linha do ADR na tabela da seção 10. Se o ADR altera outro, anote a alteração no ADR antigo (linha "Alterado pelo ADR NNNN") sem reescrever a decisão original.
6. **Dúvidas:** o que não estiver decidido vai para `docs/perguntas.md` com a opção conservadora em uso.
7. **Pull request:** próprio ou junto da fatia que motivou a decisão. Cite o ADR na descrição. Como `docs/adr/` é caminho crítico, o agente abre o pull request e avisa o revisor; o merge é do revisor, pelo GitHub (ADR 0041, adendo 2).
