# Perguntas abertas

Regra (seção 1, item 3): dúvida não especificada é registrada aqui; até a resposta, vale a opção mais conservadora, anotada como suposição.

## Herdadas do documento de visão (seção 1)

P-01 a P-08 estão descritas na seção 1 de `docs/visao-arquitetura.md`, que é a fonte delas. P-03 está resolvida (v0.7).

## Abertas no planejamento do M0 (19/12/2026)

Detalhe e contexto em `docs/marcos/M0.md`.

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-09 | Quem cria a `main`? | O revisor autorizou o agente a configurar o GitHub; o agente fez o commit inicial na `main` (conteúdo original, sem alterações) antes da proteção, em 19/12/2026. Daí em diante, só por pull request | **Respondida** em 19/12/2026 | — | Charles |
| P-10 | Quem emite os SVIDs SPIFFE nos perfis `compose` e `kind`? | SPIRE só no `k8s-onprem`/`kind`; CA de desenvolvimento com IDs SPIFFE no `compose`; verificador único no `core` (ADR 0040) | **Respondida** em 19/12/2026 | — | Charles |
| P-11 | Selo PKCS#11 do OpenBao 2.7 virou plugin externo | ADR 0028 mantido; plugin e biblioteca PKCS#11 na imagem; SHA-256 do plugin conferido na esteira (V-27) | **Respondida** em 19/12/2026 | — | Charles |
| P-12 | O Object Lock do SeaweedFS impede apagar versão travada? | O teste de contrato CT-01 a CT-11 do M0 decide, rodando contra a 4.58; se falhar, nova pergunta + ADR trocando o backend do `compose` | **Respondida** em 19/12/2026 (procedimento) | F08 do M0 | Charles |
| P-13 | Âncora de auditoria sem carimbo RFC 3161 até o M4 (o `signer` só chega no M4) | Raiz de Merkle em objeto WORM sem carimbo no M0; carimbo no M4 | **Respondida** em 19/12/2026 (proposta aceita) | M4 | Charles |
| P-14 | Repositório público ou privado? Qual registro de imagens? | Registro `ghcr.io`. Visibilidade: primeiro privado; depois **público**, por decisão da P-19 | **Respondida** em 19/12/2026 | — | Charles |
| P-15 | Licença do projeto (P-07) e política de licenças de dependências | Sem cabeçalho de licença; aceitas MIT, Apache-2.0, BSD-2/3-Clause, ISC, MPL-2.0, Unicode-3.0 e Zlib; copyleft forte recusado. **Rever no M4:** DSS do `signer` é LGPL-2.1 (V-31); veraPDF é GPLv3+ ou MPLv2+ (V-32) | **Respondida** em 19/12/2026; revisão no M4 | Revisão no M4 | Charles |
| P-16 | Sistemas operacionais suportados para `make dev` | **Alterada em 20/12/2026:** o desenvolvimento passa a ser feito em sessões de nuvem do Claude Code (Ubuntu 24.04 com Docker), não mais em WSL2 no Windows. Máquina da sessão: 4 vCPU, 16 GB de memória e 30 GB de disco; os limites são o risco R12 do M0. `make dev` continua devendo funcionar em Linux e macOS; o Windows deixa de ser ambiente de desenvolvimento, mas o validador de pacotes continua com job em runner Windows na CI (F02). Resposta anterior (19/12/2026): WSL2 + Docker Desktop no Windows | **Respondida** em 19/12/2026; **alterada** em 20/12/2026 | — | Charles |
| P-17 | Pilha de observabilidade completa no `make dev`? | OTLP sempre; Prometheus, Loki, Tempo e Grafana só em `make dev-obs`; pilha completa na pipeline | **Respondida** em 19/12/2026 (proposta aceita) | — | Charles |
| P-18 | Identidade do agente no GitHub | Sem conta separada: equipe de duas pessoas (revisor + agente), pull requests saem da conta do revisor (ADR 0041) | **Retirada** em 19/12/2026 | — | Charles |
| P-19 | Como cumprir o C6 com a conta no plano Free? | Repositório **público** desde 19/12/2026, com *ruleset* `proteger-main`. Sem arquivo de licença até a P-07. C6 redefinido pelo ADR 0041 | **Respondida** em 19/12/2026 | — | Charles |
| P-20 | O agente pode fazer merge? | Sim, conforme o adendo 2 do ADR 0041: o agente faz merge só de pull request sem caminho crítico e com verificações verdes; pull request com caminho crítico é mesclado pelo revisor, pelo GitHub | **Respondida** em 19/12/2026 (PR #6) | — | Charles |

## Da proposta v0.9.3 (19/12/2026)

Detalhe em `docs/propostas/v0.9.3.md`. A análise do e-ARQ chamava a P-21 de "P-18"; foi renumerada porque a P-18 já existia.

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-21 | Marca d’água digital (e-ARQ 7.7.1, obrigatório): o Jequitibá extrai informação de marca d’água ou registra a dispensa quando o órgão não usa? | Dispensa registrada por órgão como padrão; extrator (nos `doc-workers` ou como extensão `extract-metadata`) só para órgão que declarar uso; nada implementado antes do M5 | **Respondida** em 19/12/2026: opção conservadora aprovada | — | Charles |
| P-22 | Status da matriz do e-ARQ (`docs/conformidade/`): Apêndice B normativo ou referência controlada? | **Apêndice B normativo** (opção a), aplicado na v0.9.3 | **Respondida** em 19/12/2026 | — | Charles |

## Da proposta v0.9.4 (19/12/2026)

Detalhe em `docs/propostas/v0.9.4.md` e no ADR 0044.

| ID | Pergunta | Opção em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-23 | Borda pública: aceitar cliente sem troca de chaves híbrida? | Sim no portal do cidadão e no verificador público, com métrica por órgão; não na API de órgãos nem em conexões internas | **Respondida** em 19/12/2026 (opção da proposta confirmada pelo revisor) | — | Charles |
| P-24 | Hash da trilha: manter SHA-256 ou adotar SHA-384 para registros novos? | Manter SHA-256 com `hash_alg` em cada registro (troca futura sem migração); reavaliar no M12 | **Respondida** em 19/12/2026 (opção da proposta confirmada pelo revisor); reavaliar no M12 | Reavaliar no M12 | Charles |
| P-25 | Keycloak e TLS híbrido (imagem oficial com JDK 21, V-46) | Opção (c): Envoy no mesmo namespace de rede do Keycloak, TLS híbrido e acesso só por `localhost`; removido quando o Keycloak passar sozinho no item 11, qualquer que seja o JDK; saída Keycloak → PostgreSQL como exceção do item 11 até 31/03/2027 (prazo confirmado pelo revisor em 19/12/2026), porque o `postgres_proxy` é contrib sem cobertura de segurança (ADR 0045, V-48) | **Respondida** em 19/12/2026 | Exceção até 31/03/2027 | Charles |

## Da revisão da F01 (19/12/2026)

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-26 | Credencial separada para o agente, sem permissão de merge, para que o servidor exija a aprovação de outra conta (risco residual do ADR 0041) | Equipe atual: revisor, agente de código e Claude do chat, com risco de erro e não de abuso. Vale o adendo 2 do ADR 0041: o agente faz merge só fora dos caminhos críticos, e o merge com caminho crítico é do revisor, pelo GitHub. Reavaliar quando houver outros colaboradores | Aberta (para quando houver outros colaboradores) | Quando houver outros colaboradores | Charles |

## Da proposta v0.9.5 (19/12/2026)

Detalhe em `docs/propostas/v0.9.5.md`.

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-27 | Em que marco entra o importador genérico (RF-CMP-07)? | M9, junto do migrador do SEI | **Respondida** em 19/12/2026 | — | Charles |
| P-28 | Formato de entrada do importador genérico | E-ARK SIP em BagIt (canônico) e CSV + arquivos em BagIt (simplificado), ambos com manifesto assinado pelo órgão | **Respondida** em 19/12/2026 | — | Charles |
| P-29 | Instrumentos arquivísticos de estados e municípios | Estados e municípios importam o próprio plano de classificação e a própria tabela de temporalidade no mesmo formato da planilha do Arquivo Nacional; o assistente não exige instrumento federal | **Respondida** em 19/12/2026 | — | Charles |

## Da proposta v0.9.6 (19/12/2026)

Detalhe em `docs/propostas/v0.9.6.md`. Na proposta original eram P-27 a P-29; foram renumeradas porque esses números são da v0.9.5.

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-30 | Quais tipos podem iniciar em modo controlado no piloto? | Somente tipos fictícios vinculados explicitamente no laboratório; os demais seguem guiados | Aberta | Antes do M10 | Charles |
| P-31 | Qual atribuição institucional pode ativar versões e autorizar migração individual? | Sem concessão implícita ao publicador; fora do laboratório, bloqueado até existir política aprovada | Aberta | Antes do plano do M3 | Charles |
| P-32 | Como tratar alteração durante uma consulta já distribuída? | Preservar o trabalho anterior, sinalizar revisão superada e exigir reenvio explícito, sem reaproveitar automaticamente o resultado | Aberta | Antes do plano do M3 | Charles |

## Da revisão geral de 12/2026 (19/12/2026)

Detalhe em `docs/revisoes/revisao-geral-2026-12.md`.

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-33 | Permissões de `kubectl` e `bao` no `.claude/settings.json` (achado R-21) | Hoje os dois estão negados sem exceção. Na F12: `kubectl` liberado só no contexto do `kind` local e `bao` só no endereço do cofre de desenvolvimento. A mudança é feita pelo revisor, porque altera permissões do agente | Aberta | Antes da F12 | Charles |
| P-34 | Itens deixados ao revisor pelo adendo 2 do ADR 0041 (achado R-29): reduzir o `.github/CODEOWNERS` à lista curta, retirar as regras `ask` de `.claude/**` e `CLAUDE.md` e, se quiser, a trava de gravação pelo shell | Mantido o estado atual: lista longa no CODEOWNERS (reproduzida na seção 15), regras `ask` e trava. O falso positivo da trava foi aceito como está (R-52), com o contorno de passar o texto por arquivo | **Parcialmente respondida** em 20/12/2026: o CODEOWNERS fica com a lista longa e ganha as travas da cadeia de verificação (adendo 3); regras `ask` e trava de gravação pelo shell continuam | — | Charles |

## Das sessões de nuvem (20/12/2026)

| ID | Pergunta | Opção em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-35 | E-mail dos commits nas sessões de nuvem, cuja configuração de git começa vazia | **E-mail pessoal do revisor**, por decisão dele, configurado no script de preparação do ambiente (`git config --global`). **Muda a decisão da F00**, que mantinha o e-mail pessoal fora do histórico público com o endereço `noreply` do GitHub. O revisor foi avisado de que o repositório é público e de que o e-mail aparece no histórico dos commits novos dos ramos (o *squash* na `main` usa a conta do GitHub de quem faz o merge) | **Respondida** em 20/12/2026 | — | Charles |
| P-36 | Exceção temporária do revisor: o agente pode mesclar todos os pull requests, inclusive os de caminho crítico, com a verificação verde, até o revisor reativar a lista do CODEOWNERS | **Decisão do revisor de 19/12/2026 (noite, horário de Brasília), não aplicada.** A mensagem diz que a lista de caminhos críticos do `.github/CODEOWNERS` foi desativada por pull request já mesclado. Na conferência (`main` em `cde83e7`), o arquivo continua com a lista completa: o último commit que o tocou é o #10, e o merge seguinte é só o #11. O portão de merge do agente (`.claude/hooks/portao_merge.py`) lê essa lista e nega o merge. **Opção conservadora em uso:** vale o adendo 2 do ADR 0041. O agente mescla só pull request sem caminho crítico e com verificação verde; os de caminho crítico ficam abertos para o revisor. Se a exceção for mantida, falta mesclar a mudança do CODEOWNERS. Se ela virar regra, precisa de adendo ao ADR 0041 (regra "decisão técnica só muda por ADR") | **Substituída** em 20/12/2026 pelo adendo 3 do ADR 0041 (autonomia de merge na fase de construção, até o M10) | — | Charles |

## Da F04 do M0 (20/12/2026)

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-37 | Domínio de confiança SPIFFE e restrições da CA de desenvolvimento do `compose` (o ADR 0040 diz `spiffe://<domínio-de-confiança>/<serviço>` sem fixar o domínio) | Domínio `jequitiba.local` (variável `JEQUITIBA_TRUST_DOMAIN`); CA de 90 dias e certificados de serviço de 7 dias, ECDSA P-256 (certificado clássico, ADR 0044), regerados pelo `make dev` quando faltam ou vencem. **Sem `nameConstraints` na CA:** o BoringSSL do Envoy 1.40 recusou a cadeia com qualquer restrição de nome (V-70); a mitigação é a validade curta e a chave da CA fora de imagem e repositório. Para os perfis reais, o domínio de cada instalação é decidido no `jequitiba init` (RF-PLT-08) | Aberta | Antes da F06 (verificador SPIFFE do `core`) | Charles |
| P-38 | SoftHSM e mecanismo do selo no `make dev` | O SoftHSM v2 2.7.0 é compilado da tag oficial numa etapa UBI, porque a UBI não o empacota (V-64, V-67). O selo usa chave AES-256 com `AES_GCM`: com RSA-OAEP o SoftHSM falhou no `DecryptInit`, e AES-GCM é o mecanismo preferido do OpenBao e o AEAD da lista fechada do crate `crypto`. No HSM real do órgão, o mecanismo é confirmado no aceite do perfil | Respondida pelo agente (decisão técnica de desenvolvimento, sem efeito em produção) em 20/12/2026; revisão do revisor no PR da F04 | — | Charles |
| P-39 | Envoy ao lado do gateway S3 do SeaweedFS | O TLS do gateway S3 (Go) não deixa restringir os grupos de troca de chaves (V-71). Mesmo padrão do ADR 0045: o S3 escuta só em `127.0.0.1` e um Envoy no mesmo namespace de rede faz o TLS 1.3 só com `X25519MLKEM768`. O filer fica em `127.0.0.1`, inalcançável (CT-10). Se o padrão ficar, vira adendo ao ADR 0045 ou ADR novo, na revisão do M0 | Aberta | Relatório do M0 | Charles |
| P-40 | Alcance da exceção Keycloak → PostgreSQL no item 11 e pendências de endurecimento do `compose` (revisão de segurança da F04) | `ssl_groups` vale para o servidor inteiro: a exceção do ADR 0045 (até 31/03/2027) deixa **toda** a porta 5432 aceitar troca clássica, e o relatório do item 11 diz isso. Mitigações já no `compose`: `clientcert=verify-full` no `pg_hba` (CN do certificado = usuário) e certificado de cliente do Keycloak no JDBC. Os demais clientes do banco (o `core`, na F05/F06) forçam o híbrido do lado deles, com teste. **Fica para as fatias seguintes:** ACL do Valkey por identidade (F06); `.gitleaks.toml` com regras do projeto; imagem do `compose` assinada (F11) | Aberta | F06 (core) e F11 | Charles |

## Da F07 do M0 (20/12/2026)

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-41 | `cargo audit` acusa o `chrono` 0.4.46 sem manutenção (RUSTSEC-2026-0543), presente no `Cargo.lock` como dependência opcional do `serde_with`, que vem pelo `cedar-policy` (ADR 0006, obrigatório) | Exceção **só** no `cargo audit` (`.cargo/audit.toml`), com motivo: o `chrono` não é compilado (`cargo tree -i chrono` vazio), e o `cargo-deny`, que lê o grafo, não o acusa. O `scripts/check.py` reprova se o `chrono` passar a ser compilado, o que derruba a exceção. Rever quando o `cedar-policy` ou o `serde_with` mudarem | **Respondida** em 20/12/2026: exceção aceita pelo revisor, com a trava no `check.py`; rever a cada atualização do Cedar | — | Charles |
| P-42 | Licença `Apache-2.0 WITH LLVM-exception` (só acrescenta permissões ao Apache-2.0, sem *copyleft*) fora da lista da P-15 | Exceção **por crate** no `deny.toml` (`ar_archive_writer`, dependência de build do `psm`, que vem pelo `stacker` dentro do `cedar-policy-core`); a lista geral da P-15 não muda. Se o revisor aceitar a licença em geral, ela entra na lista e a exceção sai | **Respondida** em 20/12/2026: exceção por crate aceita pelo revisor; a lista da P-15 não muda | — | Charles |
| P-43 | Recursos das ações A3 antes dos marcos que os criam | No esquema Cedar, as ações A3 valem para `Document` e `Case` até existirem `Summons`, `DispositionBatch`, `AIProposal` e os demais; cada marco acrescenta o tipo próprio ao `appliesTo` sem tirar a ação do `forbid` | Aberta | Marcos M2 a M5 | Charles |
| P-44 | Leitura entre órgãos: a política da seção 11 usa `resource.accessLevel != "confidential"`, o que deixa passar qualquer nível desconhecido ou futuro (revisão de segurança da F07) | Lista do que pode passar: `["public", "restricted"].contains(resource.accessLevel)`; nível desconhecido não passa (teste com `"sigiloso"`, `"Confidential"` e vazio). Diverge do texto da seção 11: propor o ajuste na próxima revisão do documento ou tipar os níveis como enumeração no esquema | **Respondida** em 20/12/2026: opção conservadora aceita pelo revisor e aplicada ao trecho Cedar da seção 11 | — | Charles |
| P-45 | Bloqueio A3: o trecho Cedar da seção 11 nega só `ai`, `mcp` e `extension`, mas a seção 11 (motor declarativo, item 2) e o ADR 0049 dizem que A3 só é aceito por canal humano (`ui` ou `mobile`); com a lista de proibidos, `api` (apps externos, *break-glass*) e canais futuros passariam | Lista dos permitidos: `forbid … when { !["ui", "mobile"].contains(context.actingVia) }`; teste nega A3 por `api`. Corrigir o trecho Cedar da seção 11 na próxima revisão do documento | **Respondida** em 20/12/2026: opção conservadora aceita pelo revisor e aplicada ao trecho Cedar da seção 11 | — | Charles |

## Da F06a do M0 (20/12/2026)

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-46 | O cliente TLS interno (`crates/crypto::tls::client_config`) exige o nome DNS do servidor (webpki) **e** a identidade SPIFFE esperada. SVIDs do SPIRE costumam ter só o SAN URI, sem DNS | Exigir os dois (mais restritivo). No `compose`, a CA de desenvolvimento emite os dois. Antes da F12 (SPIRE no `kind`), decidir entre emitir SVID com SAN DNS (`dns_names` no registro do SPIRE) ou validar só o SPIFFE, com ADR se mudar | Aberta | Antes da F12 | Charles |

## Da F06b do M0 (21/12/2026)

| ID | Pergunta | Opção conservadora em uso | Estado | Prazo | Responsável |
| --- | --- | --- | --- | --- | --- |
| P-49 | Algoritmo de assinatura dos tokens do Keycloak na lista fechada do crate `crypto` (ADR 0044 não o nomeia) | Só **RS256** (padrão do Keycloak), com finalidade própria (`TokenSignature`, só verificação); qualquer outro `alg`, inclusive `none`, `HS256`, `PS256` e `ES256`, é recusado antes da verificação. Mudança para PS256 ou ES256 exige trocar a chave do realm e a lista | Respondida: ADR 0044, adendo 1 (21/12/2026) | Antes da F06b, parte 2 (borda) | Charles |

## Da F08 do M0 (21/12/2026)

| # | Pergunta | Opção conservadora em vigor | Situação | Prazo | Quem responde |
| --- | --- | --- | --- | --- | --- |
| P-50 | Quem cria o bucket com versionamento e Object Lock no `compose` e nas implantações | Provisionamento com credencial administrativa separada, fora da aplicação (`S3ObjectStore::create_bucket_with_object_lock`, chamado só pelo preparo do ambiente). A credencial da aplicação tem só as permissões de Object Lock e **não** tem `Admin` nem `BypassGovernanceRetention` (o teste prova que ela não cria bucket). No `compose`, o bucket entra quando o `core` subir no perfil (F09/F10) | Aberta | F10 | Charles |
| P-51 | Modo *governance* do Object Lock na porta `ObjectStore` | A porta só oferece COMPLIANCE: o *governance* aceita *bypass* e não serve a documento arquivístico (ADR 0026, item 8). Se algum caso pedir *governance* (por exemplo, rascunho), entra por ADR | Aberta | M2 | Charles |

## Da F06b do M0, parte 2 (21/12/2026)

| # | Pergunta | Opção conservadora em vigor | Situação | Prazo | Quem responde |
| --- | --- | --- | --- | --- | --- |
| P-52 | Validade da resposta "sessão não revogada" no cache da denylist | 30 s (`NEGATIVE_TTL`). A revogação grava primeiro no PostgreSQL e depois `1` no Valkey; se o Valkey falhar nessa hora, a sessão já validada pode ser aceita por até 30 s. Sem cache ou com erro, a consulta vai ao banco; banco fora recusa com 503. A revogação pela aplicação só entra com o `AuditEvent` na mesma transação (F09). O `0` é gravado com `SET NX`, para não sobrescrever um `1` gravado durante a consulta. **Risco aberto:** o Valkey só confere a CA do certificado cliente, então outro serviço interno comprometido pode gravar `0` em `jq:sessao:*`; na parte 2b, usuário ACL do `core` restrito ao prefixo | Aberta | F09 | Charles |
| P-53 | TLS do `core` para o PostgreSQL (`clientcert=verify-full`) | O `sqlx` só faz TLS com a própria configuração do rustls (`tls-rustls-aws-lc-rs`), fora do `crates/crypto` e com *fallback* clássico no cliente. Até decidir, a borda roda só nos testes (PostgreSQL local sem TLS). Opções para a parte 2b: (a) adendo ao ADR 0044 aceitando o `sqlx` com aws-lc-rs e conferindo o grupo negociado pelo `pg_stat_ssl`; (b) *sidecar* Envoy de saída no `core`, como no Keycloak (ADR 0045). Opção conservadora: (b) | Aberta | F06b, parte 2b | Charles |

## Suposições em vigor (M0)

- S-1: *claim* `tenant_id` no JWT, um tenant por token.
- S-2: suíte de isolamento do M0 com esquema de teste separado, nunca migrado em produção.
- S-3: ADRs 0001–0039 transcrevem a seção 10 sem mudar decisões; os arquivos dos ADRs alterados por ADRs posteriores (0026, 0031, 0036, 0037) nascem com a linha "Alterado pelo ADR NNNN".
- S-4: `audit_ledger` particionado por mês de `at`.
- S-5: pipeline no GitHub Actions (V-16); imagens no `ghcr.io` (P-14, respondida).
- S-6: até a tabela de pessoas do M1, `person_id` do `RequestContext` é o `sub` do Keycloak (UUID do usuário no realm).
