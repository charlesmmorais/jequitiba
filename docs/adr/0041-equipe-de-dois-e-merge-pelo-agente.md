# ADR 0041 · Equipe de duas pessoas e merge pelo agente

- **Status:** aceito pelo revisor humano em 19/12/2026 (merge do pull request #1). **Adendo de 19/12/2026** (revisão da F01, no fim deste arquivo): aprovação presa ao commit, marcador postado só pelo revisor, governança do agente protegida e risco residual da conta única.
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
