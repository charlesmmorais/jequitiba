# ADR 0041 · Equipe de duas pessoas e merge pelo agente

- **Status:** aceito pelo revisor humano em 19/12/2026 (merge do pull request #1). **Adendo 1 de 19/12/2026** (revisão da F01): aprovação presa ao commit, marcador postado só pelo revisor, governança do agente protegida e risco residual da conta única. **Adendo 2 de 19/12/2026** (em vigor desde o merge do pull request #6): governança simplificada; o revisor faz o merge de todo pull request com caminho crítico e o marcador deixa de existir. **Adendo 3 de 20/12/2026** (em vigor desde o merge do seu pull request, até o início do M10): autonomia de merge na fase de construção. Os três adendos estão no fim deste arquivo.
- **Altera:** ADR 0031 e a seção 15 ("Papéis" e "Caminhos com revisão humana obrigatória"), além do critério C6 do M0.
- **Relacionados:** ADR 0031 (desenvolvimento por Claude Code com guardrails verificáveis); `docs/marcos/M0.md`; perguntas P-09, P-18 e P-19.

## Contexto

A seção 15 supõe uma equipe com revisor humano, responsável de segurança e agente, em que o agente não faz merge na `main`, e um critério do M0 (C6) que torna o merge impossível sem aprovação humana.

Em 19/12/2026, o revisor decidiu:

1. O sistema é desenvolvido só por ele e pelo agente (Claude Code).
2. O agente trabalha com a conta GitHub do revisor; não há conta separada (P-18 retirada).
3. O agente também pode fazer o merge.

Fatos que limitam as opções:

- O GitHub não deixa o autor de um pull request aprová-lo. Como os pull requests saem da conta do revisor, exigir aprovação no servidor travaria todo merge (V-33).
- O repositório é público no plano Free, o que permite *rulesets*, verificações obrigatórias e bloqueio de push direto, push forçado e exclusão da `main` (V-33).

## Decisão

1. **Proteção no servidor** (*ruleset* `proteger-main`, sem exceções): toda mudança na `main` entra por pull request; push forçado e exclusão bloqueados; histórico linear; merge só por squash; conversas resolvidas antes do merge. Aprovação de outra pessoa **não** é exigida, porque só existe uma conta.
2. **Verificações obrigatórias:** a partir da fatia F02, os jobs da pipeline (formatação, lint, testes, isolamento, verificador de migrações, varredura de segredos, validador de pacotes) entram como *status checks* obrigatórios no *ruleset*. Sem eles verdes, nenhum merge acontece, nem do agente nem do humano.
3. **O agente pode fazer merge** de pull request próprio, por squash, quando todas estas condições valerem:
   - todos os *status checks* obrigatórios estão verdes;
   - o pull request não toca nenhum **caminho crítico** (lista da seção 15: `policies/`, `db/migrations/`, `db/security_definer_allowlist.txt`, `crates/core/src/platform/`, `deploy/openbao/`, `deploy/tofu/`, `apps/signer/`, `crates/mcp/`, `crates/control-plane/`, `crates/ext-runner/`, `sdk/wit/`, `sdk/esquema/`, `.claude/`, `CLAUDE.md`, `REVIEW.md`, `.github/` e `docs/adr/`);
   - a revisão automática e os subagentes de revisão (`revisor-seguranca`, `revisor-rls`, `revisor-arquivistico`, quando aplicáveis) não deixaram achado bloqueante aberto;
   - nenhuma dependência nova sem a justificativa exigida pela regra 3 da seção 15.
4. **Caminhos críticos:** quando o pull request toca algum deles, o merge exige o "aprovado" explícito do revisor, dado no próprio pull request (comentário) ou na conversa com o agente, registrado no pull request. O agente faz o merge só depois desse registro, ou o próprio revisor faz.
5. **Arquivo `CODEOWNERS`:** continua listando os caminhos críticos. Ele não bloqueia o merge no servidor (não há segunda conta), mas marca no pull request quais caminhos exigem o "aprovado" do item 4. A verificação que confere a regra do item 3 entra na F01 como gancho do agente: antes de `gh pr merge`, o agente lista os arquivos alterados e recusa o merge se algum caminho crítico aparecer sem o "aprovado" registrado.
6. Continuam proibidos ao agente, sem exceção: push direto ou forçado na `main`, alterar o *ruleset* ou as configurações de segurança do repositório sem pedido explícito do revisor, publicar em produção e ler segredos reais.

## Consequências

- O critério C6 do M0 passa a ser: "merge na `main` só por pull request, com verificações obrigatórias verdes; caminhos críticos só com aprovação humana registrada". A primeira parte é garantida pelo servidor; a segunda, pelo gancho do agente e pelo registro no pull request.
- A garantia contra um merge indevido em caminho crítico deixa de ser do servidor e passa a depender do gancho do agente e da disciplina do revisor. É um risco aceito explicitamente e revisto se a equipe crescer.
- Se entrar uma segunda pessoa ou uma conta própria para o agente, um novo ADR volta a exigir aprovação no servidor para os caminhos críticos (`require_code_owner_review`).
- O ADR 0031 continua valendo no resto: permissões negadas a segredos e produção, ganchos que rodam as verificações e subagentes de revisão.

## Alternativas descartadas

- Exigir aprovação no servidor com uma só conta: trava todo merge, ou obriga o administrador a usar *bypass*, o que esvazia a regra.
- Conta separada para o agente: recusada pelo revisor (simplicidade da equipe de dois).
- Agente sem permissão de merge: recusada pelo revisor.

## Adendo de 19/12/2026 · Revisão da F01

Pedido pelo revisor antes de aprovar a F01 (pull request #4). Ajusta os itens 4 e 5 da decisão.

1. **Aprovação presa ao commit.** O "aprovado" para caminho crítico é um comentário do revisor no pull request com o texto exato `Aprovação do revisor registrada: <SHA>`, em que `<SHA>` é o SHA completo (40 caracteres) do commit atual do pull request (`headRefOid`). O portão só aceita se o SHA for o atual: commit novo invalida a aprovação, e o revisor precisa registrá-la de novo.
2. **Só o revisor posta o marcador.** O portão nega ao agente qualquer comando que poste ou edite comentário, revisão ou corpo contendo o marcador, sem diferenciar acento nem caixa: `gh pr comment`, `gh pr review`, `gh pr edit`, `gh issue comment`, `gh issue edit`, `gh api` (rotas de issues, pulls e graphql) e `curl` para a API do GitHub. Isso vale também com o texto vindo de arquivo (`--body-file`, `-F`, `--input`, `campo=@arquivo`), que o portão lê. Texto vindo da entrada padrão é negado, porque não pode ser inspecionado.
3. **Governança protegida.** Edições em `.claude/**` e em `CLAUDE.md` pelas ferramentas de edição pedem confirmação do revisor (`ask` no `settings.json`). O portão nega comandos de shell que gravem nesses caminhos: `sed -i`, `perl -i`, `tee`, redirecionamento, `mv`, `cp`, `rm`, `touch`, `git checkout` ou `git restore` e scripts que abram arquivo para escrita.

### Risco residual

O agente trabalha com a conta GitHub do revisor. Os controles acima leem o texto dos comandos e as configurações do próprio repositório; eles **não** distinguem, no GitHub, um comentário do revisor de um comentário do agente. Continuam possíveis, se o agente agir contra as regras:

- postar o marcador por um caminho que o portão não reconhece (código ofuscado, montagem do texto em tempo de execução, outro cliente HTTP, navegador);
- desligar os próprios controles por caminho não coberto pelo portão (por exemplo, trocar de ramo para um em que `.claude/` seja diferente);
- fazer merge pela interface web ou pela API com a mesma credencial.

Mitigações em vigor: ruleset da `main` sem exceções no servidor; *status checks* obrigatórios a partir da F02; histórico de comentários e da *timeline* do pull request visível ao revisor; mudanças em `.claude/` e `CLAUDE.md` tratadas como mudança de segurança. **Conferência do revisor:** antes de considerar um merge válido, o revisor confere que o comentário de aprovação com o SHA foi escrito por ele.

A solução definitiva é uma credencial separada para o agente, **sem permissão de merge**, de modo que o servidor exija a aprovação de outra conta. Registrada como pendência **P-26** em `docs/perguntas.md`.

## Adendo 2 de 19/12/2026 · Governança simplificada

- **Status:** em vigor desde o merge do pull request #6 (19/12/2026). **Substitui** o adendo 1 nos itens 1 e 2 e ajusta a decisão (itens 3 a 5).

### Contexto

A equipe é o revisor humano, o agente de código e o Claude do chat. O risco a controlar é **erro**, não abuso. O adendo 1 criou um marcador de aprovação preso ao SHA e uma varredura de comentários para impedir o agente de se aprovar. Isso pesou no dia a dia sem cobrir o risco real, que é o agente mesclar por engano uma mudança sensível.

### Decisão

1. **Merge pelo agente:** só quando o pull request **não** toca caminho crítico e as verificações obrigatórias estão verdes, sempre por squash.
2. **Pull request com caminho crítico:** o agente só abre e avisa o revisor. **O merge é sempre do revisor, pelo botão do GitHub.** O portão nega ao agente qualquer `gh pr merge` desse pull request, sem exceção. Não existe mais marcador de aprovação.
3. **Caminhos críticos** (lista em `.github/CODEOWNERS`, lida pelo portão): `db/migrations/`, `policies/`, `crates/crypto/`, `deploy/openbao/`, `.claude/` e `CLAUDE.md`.
4. **O portão fica com:**
   - nada de push na `main` e nada de push forçado;
   - merge só por squash e com as verificações verdes;
   - merge negado ao agente em pull request com caminho crítico.

   Saem o marcador com SHA e a varredura de comentários, `gh api` e `curl`.
5. **Ficam:**
   - as proibições de leitura de segredos;
   - o gancho pós-edição;
   - a trava de encerramento com a verificação falhando;
   - os subagentes revisores de segurança e de RLS.
6. **As confirmações (`ask`) de edição em `.claude/**` e `CLAUDE.md` saem**, porque não funcionavam no modo automático.
7. **P-26** continua aberta, para quando houver outros colaboradores.

### Aplicação

O agente não afrouxa os controles que valem sobre ele mesmo. O pull request deste adendo aplica só o que não afrouxa nada:

- o portão sem o marcador e sem a varredura de comentários, e com o merge de caminho crítico sempre negado ao agente, o que é mais restrito que o adendo 1;
- os testes, o `CLAUDE.md`, o `REVIEW.md` e o documento de visão.

O **revisor** aplica, por conta própria, o que reduz os controles do agente:

- a lista reduzida do item 3 no `.github/CODEOWNERS`;
- a remoção das regras `ask` do item 6 no `.claude/settings.json`;
- se quiser, a remoção da trava do portão contra gravar em `.claude/` e `CLAUDE.md` pelo shell. O item 4 não a lista entre o que fica.

Até lá, valem a lista atual do `CODEOWNERS`, as regras `ask` e a trava.

### Consequências

- O revisor faz todo merge de mudança crítica pelo GitHub; o agente faz os demais.
- Nenhum comentário tem efeito de aprovação; a revisão do revisor é o próprio clique no merge.
- Fica o risco residual do adendo 1: com a mesma conta, o agente conseguiria mesclar pela interface web ou pela API. A regra é de processo, o portão previne o erro, e a P-26 resolve quando houver mais pessoas.

### Situação dos itens deixados ao revisor (atualizado em 19/12/2026)

A lista reduzida de caminhos críticos, a retirada das regras `ask` e a eventual retirada da trava de gravação pelo shell estão registradas como pendência **P-34**, com o revisor como responsável. Até a decisão, valem a lista longa do `.github/CODEOWNERS` (que a seção 15 do documento de visão reproduz), as regras `ask` e a trava. A trava continua, com o falso positivo do lado seguro aceito como está (achado R-52 da revisão geral de 12/2026; contorno: passar o texto por arquivo).

## Adendo 3 de 20/12/2026 · Autonomia de merge na fase de construção

- **Status:** pedido pelo revisor em 20/12/2026; em vigor desde o merge do pull request que o introduz (merge do revisor) **até o início do M10**. **Altera** o item 2 do adendo 2 durante esse período.

### Contexto

O revisor quer intervir o mínimo possível durante a construção: o agente faz tudo, e ele confere depois. Com o adendo 2, todo pull request com caminho crítico esperava o merge do revisor, e quase toda fatia do M0 toca algum (`crates/core/src/platform/`, `db/migrations/`, `policies/`, `.github/`). Isso fazia as fatias empilharem e gerava conflitos a cada merge. O risco a controlar continua sendo **erro**, não abuso (adendo 2).

### Decisão

1. **Até o início do M10**, o agente mescla também pull request que toca caminho crítico, por squash, quando **todas** estas condições valem:
   - as quatro verificações obrigatórias do *ruleset* rodaram e estão verdes: `verificacao (make check)`, `segredos (gitleaks)`, `validador de pacotes (Windows)` e `perfil compose (make dev + make dev-teste)`;
   - o subagente `revisor-seguranca` revisou o **commit atual** do pull request, não deixou achado bloqueante nem importante aberto e publicou no pull request o marcador `<!-- revisor-seguranca: aprovado <SHA> -->` com o SHA completo desse commit;
   - se o pull request toca `db/` (migrações, allowlist, verificador), também o `revisor-rls`, com o marcador `<!-- revisor-rls: aprovado <SHA> -->`.

   Commit novo invalida as aprovações: o portão compara o SHA do marcador com o do commit atual.
2. **Portão (`.claude/hooks/portao_merge.py`).** Lê `.claude/governanca.json`: a chave `autonomia_merge_criticos`, as verificações obrigatórias e os revisores exigidos por caminho. Nega o merge quando falta verificação obrigatória, quando alguma não está verde ou quando falta aprovação do commit atual. Com o arquivo ausente ou ilegível, falha fechado e volta ao adendo 2.
3. **`.github/CODEOWNERS`** continua a lista dos caminhos críticos e passa a incluir as travas da cadeia de verificação: `deny.toml`, `.cargo/`, `scripts/check.py`, `db/verificar_migracoes.py` e `crates/arch-tests/`.
4. **Ruleset `proteger-main`:** passa a exigir as quatro verificações. Para isso, o `perfil compose` roda em todo pull request. Ajuste feito pelo agente, pela API, a pedido explícito do revisor (20/12/2026).
5. **Conferência do revisor:** ao fim de cada dia de trabalho com merge, o agente escreve `docs/relatorios/AAAA-MM-DD.md` com os pull requests mesclados, os de caminho crítico em destaque. O revisor confere depois.
6. **Fim da fase:** no início do M10, o agente abre o pull request que põe `autonomia_merge_criticos` em `false`. A partir daí, volta o adendo 2: revisão e merge humanos antes de caminho crítico entrar na `main`.
7. Continuam valendo, sem mudança, as proibições do item 6 da decisão (push direto ou forçado, segredos, produção) e todas as verificações e ganchos.

### Consequências

- O merge de caminho crítico deixa de esperar o revisor durante a construção, e as fatias deixam de empilhar.
- A revisão de cada mudança crítica passa a ser do subagente, antes do merge, e do revisor humano, depois, pelo relatório diário. Uma mudança crítica errada pode ficar na `main` até a conferência; a correção é um pull request novo, que passa pelas mesmas regras.
- **Risco residual (o mesmo do adendo 1):** com uma só conta, o marcador é publicado pela mesma credencial que faz o merge. O portão impede o erro (merge sem revisão do commit atual), mas não distingue o subagente do agente principal. A regra de processo é que só o subagente revisor publica o marcador; o comentário fica visível no pull request para a conferência. A solução definitiva continua sendo a P-26.

### Alternativas descartadas

- Manter o adendo 2: atrasa a construção e empilha fatias.
- Autonomia sem a revisão do subagente: tira a única barreira antes do merge.
- Autonomia sem prazo: a fase de produção (M10 em diante) exige revisão humana antes do merge.
