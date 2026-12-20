# Revisão geral de consistência — dezembro de 2026

- **Data:** 19/12/2026
- **Revisor:** subagente com contexto limpo, só leitura. Nenhum arquivo foi criado, editado, movido ou apagado. Este arquivo foi salvo pelo agente principal com o texto do relatório, sem alterações de conteúdo.
- **Base:** commit `297c32e` da `main` (ramo `revisao/geral-2026-12`, idêntico à `main`)
- **Escopo:** `docs/visao-arquitetura.md` (v0.9.6, 1.464 linhas); `docs/adr/0040`–`0050` e a tabela da seção 10 (ADRs 0001–0050); `docs/migracao.md` (Apêndice A); `docs/conformidade/e-arq-v2.md` e `e-arq-v2-matriz.csv` (Apêndice B, 391 linhas); `docs/marcos/M0.md`; `docs/perguntas.md`; `docs/verificacao.md`; `docs/laboratorio/` (M0-P, plano do motor, `motor/verificar.py`, `motor/exemplos/*.yaml`); `docs/propostas/v0.9.3`–`v0.9.6`; `CLAUDE.md`, `REVIEW.md`, `SECURITY.md`, `.github/CODEOWNERS`; `.claude/` (settings, hooks, agents, skills).
- **Método:** leitura integral dos arquivos. Conferência por script Python, só leitura, de:
  - IDs definidos e citados;
  - contagens da matriz;
  - sincronia entre a seção 18 e `verificacao.md`;
  - caminhos e links citados.
- **Fato conhecido:** os arquivos dos ADRs 0001–0039 ainda não existem; são a fatia F03 do M0. Não conta como achado. Os achados R-26 e R-27 tratam do efeito disso nas marcações de alteração.

## Resumo

| Gravidade | Quantidade |
| --- | ---: |
| Bloqueante | 3 |
| Importante | 16 |
| Menor | 34 |
| **Total** | **53** |

**Os 5 achados mais relevantes**

1. **R-12 (bloqueante).** A linha do ADR 0041 na seção 10 ainda diz que caminho crítico exige o "aprovado" do revisor registrado. O adendo 2 removeu o marcador: o merge de caminho crítico é do revisor, pelo GitHub.
2. **R-13 (bloqueante).** O critério de pronto do M0 na seção 16 diz "merge na `main` impossível sem aprovação humana". Isso contradiz o ADR 0041 e o adendo 2, pelos quais o agente faz merge sozinho de PR sem caminho crítico. O C6 e a F01 do `M0.md` também estão no regime antigo.
3. **R-14 (bloqueante).** A seção 19, "Manifesto e permissões", diz que todo pacote tem manifesto `jequitiba.pacote/v1`. Isso contradiz o ADR 0048 e o RF-EXT-01 (v1 e v2). Na mesma linha estão o glossário ("Pacote") e o `CLAUDE.md`.
4. **R-39 (importante).** A matriz do e-ARQ não foi atualizada depois da v0.9.3:
   - 57 linhas "Lacuna", entre elas as 39 obrigatórias, já têm RF ou decisão;
   - 17 linhas ainda dizem "RF-ARQ-08 proposto";
   - a tabela "Resultado" bate com o CSV, mas superestima as lacunas.
5. **R-33 (importante).** Os acréscimos por marco da proposta v0.9.6 aprovada (seção 5) não chegaram à seção 16 para M1, M4, M5, M6, M8/M9, M10, M11, M12 e M13. Só entraram M2, M3, M7 e a lista de "depois do piloto".

## Achados

### 1. Numeração

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-01 | `docs/laboratorio/M0-P.md`, seção 5 (linhas 139–154), e `docs/propostas/v0.9.6.md` linha 39 ("P09, P10") | Os requisitos locais do M0-P se chamam P01–P16 e colidem visualmente com as pendências P-01–P-32. A colisão é da mesma natureza das que a renomeação F→L e J→EC quis evitar. "P09" e "P-09" (quem cria a `main`) já aparecem juntos. | Importante | Renomear os requisitos do M0-P (por exemplo, RP01–RP16 ou MP01–MP16) no M0-P e na proposta v0.9.6. |
| R-02 | `docs/laboratorio/motor-declarativo.md` §8.1 (linhas 397–399), linha 401 e tabela de entregas (369–375) | O T17 está entre o T15 e o T16. O texto da linha 401 diz "Os critérios T01–T16". O T17 não está atribuído a nenhuma entrega E0–E6, embora a seção 16 o ponha no M3. | Menor | Pôr o T17 depois do T16; trocar "T01–T16" por "T01–T17"; atribuir o T17 à E4 (M3). |
| R-03 | `docs/visao-arquitetura.md`, "Histórico de versões" (linhas 65–77) | Ordem quebrada: 0.5, 0.6, **0.9.6**, 0.9.5, 0.9.4… 0.8, 0.7. | Menor | Ordenar em ordem cronológica, crescente ou decrescente. |
| R-04 | `docs/perguntas.md` linhas 43–45 e 79; `docs/marcos/M0.md` linha 136 | P-15, P-16 e P-17 vêm do planejamento do M0 (M0.md §6), mas aparecem sob "Da proposta v0.9.4". A suposição S-5 tem textos diferentes: no M0.md, "registro a definir (P-14)"; no perguntas.md, "pipeline no GitHub Actions". | Menor | Mover P-15 a P-17 para a seção do M0. Unificar a S-5 (registro `ghcr.io`, P-14 respondida). |
| R-05 | `docs/marcos/M0.md` linhas 83, 107 e 119; `docs/perguntas.md` linha 18 | A P-12 e o risco R2 citam "CT-01 a CT-10", mas existe o CT-11. A condição de parada da F08 difere entre a linha 83 ("CT-03, CT-05 ou CT-07") e a linha 107 ("CT-03, CT-04, CT-05 ou CT-07"). | Menor | Usar "CT-01 a CT-11" e a mesma lista de casos de parada nos dois lugares. |

### 2. Referências cruzadas

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-06 | `docs/adr/0047` a `0050`, linha 3 | O link tem o rótulo "[Proposta v0.9.5]", mas aponta para `../propostas/v0.9.6.md`. | Menor | Trocar o rótulo por "Proposta v0.9.6". |
| R-07 | `docs/visao-arquitetura.md` linhas 674 e 1228; `docs/marcos/M0.md` linha 22 (C8) | O critério do M0 diz "ADRs 0001–0043 escritos"; o C8 diz "0001–0039 mais o 0040". Os arquivos 0040–0050 já estão em `docs/adr/`. O cabeçalho da seção 10 chama todas as linhas de "ADR inicial, a ser criado como arquivo". | Importante | Alinhar a seção 16 e o C8: "ADRs 0001–0039 transcritos na F03; 0040–0050 já em `docs/adr/`". Ajustar o cabeçalho da seção 10. |
| R-08 | `docs/visao-arquitetura.md` linhas 15, 48–61; `CLAUDE.md` linha 3 | A linha 15 diz "Este documento é a **única** fonte normativa", mas os Apêndices A e B são normativos. Na linha 61, "Os demais não vão para o repositório, salvo… `docs/contexto/`": `docs/contexto/` não existe, e `docs/laboratorio/`, `docs/propostas/` e `docs/marcos/` estão no repositório sem aparecer no "Mapa de documentos". | Menor | Dizer "fonte normativa principal; apêndices A e B subordinados". Incluir laboratório (não normativo), propostas e marcos no mapa. Corrigir a frase sobre `docs/contexto/`. |
| R-09 | Cabeçalhos com versão antiga: veja a lista abaixo | Cabeçalhos de versão e status desatualizados. | Menor | Atualizar as versões e status. Nos links fixados em commit antigo, avisar que são históricos ou trocar por caminhos relativos. |
| R-10 | Seção 18, V-33 (linha 1363), e `docs/verificacao.md` linha 50 | A coluna "Decisão que sustenta" diz "Critério C6 do M0 (merge só com aprovação humana)". O C6 foi redefinido pelo ADR 0041 e pelo adendo 2. | Menor | Trocar por "ADR 0041 (adendo 2); P-14; P-19". |
| R-11 | `docs/visao-arquitetura.md`, seção 15, "Testes" (linhas 1162 e 1166) | A linha de conformidade diz "Suíte única com os **dez** itens do ADR 0026", mas há onze (item 11, ADR 0044). A linha de ponta a ponta diz "Jornadas J1a a J7", sem a J8 (M5). | Menor | Trocar por "onze itens" e "J1a a J8". |

Cabeçalhos citados no R-09:

- `docs/migracao.md` linha 3: "Acompanha a versão 0.9.5".
- `docs/conformidade/e-arq-v2.md` linha 3: "Acompanha a versão 0.9.3".
- `docs/verificacao.md` linha 3: "(v0.9.2)".
- `docs/marcos/M0.md` linha 4: "base v0.9.2".
- `docs/laboratorio/M0-P.md` linhas 3 e 5 e `motor-declarativo.md` linhas 3–4: "Proposta para revisão", "sobre a visão v0.9.5".
- `motor-declarativo.md` linhas 81 e 432–433: links fixados no commit `bb80a05`, que é a v0.9.4.

### 3. Contradições

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-12 | `docs/visao-arquitetura.md`, seção 10, linha do ADR 0041 (linha 718) | O texto diz: "merge pelo agente com verificações verdes; caminhos críticos só com 'aprovado' do revisor registrado". O adendo 2 removeu o marcador: PR com caminho crítico só o revisor mescla, pelo GitHub. O texto normativo contradiz a governança vigente (seção 15, linha 1191; REVIEW.md; `portao_merge.py`). | Bloqueante | Reescrever: "merge pelo agente só sem caminho crítico e com verificações verdes; PR com caminho crítico é mesclado pelo revisor, pelo GitHub (adendo 2)". |
| R-13 | `docs/visao-arquitetura.md` linha 1228 (M0); `docs/marcos/M0.md` linha 20 (C6) e linha 76 (F01) | Na seção 16, o critério do M0 diz "merge na `main` impossível sem aprovação humana", o que é falso no regime vigente. O C6 diz "caminhos críticos só com aprovação humana registrada", e a F01 descreve um gancho que "recusa se algum caminho crítico aparecer sem 'aprovado' registrado". As três coisas descrevem o adendo 1 ou o texto original. | Bloqueante | Critério do M0 e C6: "merge só por PR, squash e verificações verdes; PR com caminho crítico do CODEOWNERS é mesclado só pelo revisor, pelo GitHub; o portão nega ao agente". Anotar na F01 que o gancho foi revisto pelo adendo 2. |
| R-14 | `docs/visao-arquitetura.md` linha 1403 (seção 19, "Manifesto e permissões (ADR 0036)"); linha 1303 (glossário); `CLAUDE.md` linha 38 | "Todo pacote, de qualquer camada, tem um `pacote.yaml` no formato `jequitiba.pacote/v1`" contradiz o ADR 0048, o RF-EXT-01 e a própria linha 1409 (v1 ou v2). O glossário define Pacote só com o v1. A proposta v0.9.6, §6, pedia "atualizar o trecho que hoje exige exclusivamente v1" e "a entrada Package". | Bloqueante | Usar "formato `jequitiba.pacote/v1` ou `/v2` (ADR 0048)". Separar roteiros (v1) de definições controladas (`process_definitions`, v2). Atualizar o glossário e o `CLAUDE.md`. |
| R-15 | `.claude/skills/novo-adr/SKILL.md` linha 30 (e linha 10) | O texto "O merge exige o 'aprovado' do revisor registrado no pull request" é do regime anterior. Como `docs/adr/` é caminho crítico, o merge é do revisor, pelo GitHub. A linha 10 usa como exemplo "`0046`, `0047`", números já ocupados. | Importante | Usar "PR com caminho crítico: o agente abre e avisa; o merge é do revisor, pelo GitHub (ADR 0041, adendo 2)". Trocar os exemplos por números genéricos. |
| R-16 | `.github/CODEOWNERS` linhas 1–5 (comentário) | O comentário diz que o arquivo marca "os caminhos cujo merge exige o 'aprovado' do revisor… O gancho… confere esse registro". O regime é o antigo: hoje o portão nega o merge ao agente e não confere registro. | Importante | Reescrever o comentário conforme o adendo 2. É caminho crítico, então o merge é do revisor. |
| R-17 | `docs/visao-arquitetura.md` linha 1193; ADR 0041, decisão item 3 (linha 28); `.github/CODEOWNERS` | A lista normativa de caminhos críticos não tem `/crates/crypto/`, `/security/` nem `/SECURITY.md`, que estão no CODEOWNERS. O adendo 2 também inclui `crates/crypto/`. Como o portão lê o CODEOWNERS, a prática é mais restrita que o texto; ainda assim, a regra normativa diverge. | Importante | Incluir os três caminhos na lista da seção 15, ou registrar a decisão do revisor. |
| R-18 | `CLAUDE.md` linha 9 | "Invariantes da seção 5 (1 a 12) valem sempre" deixa de fora as invariantes 13–16 da v0.9.6. | Importante | Trocar por "(1 a 16)". |
| R-19 | `SECURITY.md` linha 26 x seção 15, regra 7 (linha 1212) | O SECURITY.md diz "correção… em até 72 horas a partir da **confirmação**". O documento diz "72 horas da **divulgação** ao pull request". O marco inicial e a entrega são diferentes. | Menor | Alinhar os dois textos. |
| R-20 | `docs/visao-arquitetura.md` linhas 135, 151, 182 e 201 | A seção 3 diz "a 1.0 tem roteiros guiados" e não menciona o modo controlado. A J2 não diz que roda "só no modo guiado (ADR 0047)". O contexto Trabalho lista só "roteiros guiados". | Menor | Mencionar os dois modos (`guided` e `controlled`) nas seções 3, 4 e 5 (ver também R-34). |
| R-21 | Seção 15 linha 1198 e M0.md linha 76 x `.claude/settings.json` linhas 33–37 | O documento diz para negar `kubectl` fora de `kind-*` e `bao` fora do cofre local, e para "permitir os comandos de construção e teste". O `settings.json` nega `kubectl *` e `bao *` sem exceção e não tem lista `allow`. A regra é mais restrita e vai bloquear o uso de `kind` na F12. | Menor | Alinhar o texto ou o `settings.json` antes da F12 (caminho crítico). |
| R-22 | `docs/migracao.md` A.4 (diagrama, linha 64) e A.6 itens 1, 2 e 4 (linhas 109–112) | Algoritmos fixos ("SHA-256 por item", "AES-256… TLS 1.3"), contra o RNF-28 e o ADR 0044 (algoritmo identificado e troca de chaves híbrida). O atestado de migração aparece sem a assinatura híbrida que o ADR 0044 (item 3) e o critério do M9 exigem. O Apêndice A não recebeu a v0.9.4. | Menor | Usar "hash com algoritmo identificado (hoje SHA-256)", TLS com `X25519MLKEM768`, atestado com assinatura híbrida. |
| R-23 | `e-arq-v2-matriz.csv`, linhas 6.1.10 e 6.1.18 | A coluna "Onde" diz "RF-TRB-04..07, Temporal" com marco M2. O Temporal só entra no M5; no M2 os agendamentos ficam no PostgreSQL (ADR 0008). | Menor | Trocar por "agendamentos no PostgreSQL (M2–M4), Temporal (M5)". |
| R-24 | `docs/laboratorio/motor-declarativo.md` §4.1 (linhas 118–123) | `estimativa_centavos` aparece como "inteiro", e "`gt` compara inteiros". O ADR 0048 define o tipo Dinheiro, em centavos, com `gt` só entre dinheiro, além do tipo Data. | Menor | Alinhar o plano aos tipos do ADR 0048. |
| R-25 | `docs/visao-arquitetura.md` linha 1189 | A tabela "Papéis" lista um "Responsável de segurança". A equipe atual (adendo 2) não tem esse papel. | Menor | Anotar que, na equipe atual, o revisor humano acumula o papel. |

### 4. ADRs alterados e substituídos (marcação nos dois lados)

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-26 | Seção 10, linha do ADR 0031 (linha 708), x ADR 0041 ("Altera: ADR 0031", linha 4) | A linha do 0031 não diz "alterado pelo ADR 0041". As alternativas descartadas dela ("dar ao agente permissão de merge") contradizem o regime vigente. | Importante | Acrescentar "(alterado pelo ADR 0041 e pelo adendo 2)". Na F03, o arquivo 0031 nasce com a linha "Alterado pelo ADR 0041". |
| R-27 | Seção 10, linhas dos ADRs 0036 (713) e 0037 (714), x ADR 0048 (linha 7) e linha do 0048 (725) | O 0048 altera o alcance do 0036 e complementa o 0037, mas só o lado do 0048 está marcado. A proposta v0.9.6, §6, pedia "registrar no índice que 0048 altera 0036 e complementa 0037". A linha do 0036 ainda diz "Manifesto único `jequitiba.pacote/v1`". | Importante | Marcar as linhas do 0036 e do 0037. Incluir no plano da F03 que os arquivos 0026, 0031, 0036 e 0037 nascem com "Alterado pelo ADR NNNN" (a skill `novo-adr` pede isso no item 5). A suposição S-3 ("transcrevem sem mudar decisões") não cobre essas marcações. |
| R-28 | Seção 10, linha do ADR 0026 (linha 703), x ADR 0044 ("Altera… ADR 0026") | O item 11 foi incluído com "(ADR 0044)", mas falta a marcação explícita "alterado pelo ADR 0044", como na linha do 0042. | Menor | Acrescentar a marcação. |
| R-29 | `docs/adr/0041-…md` linha 3 (status) e linha 70 (status do adendo 2) | O texto ainda diz "Adendo 2… (proposto)" e "Entra em vigor quando o revisor fizer o merge", mas o PR #6 foi mesclado. As tarefas que o adendo deixou ao revisor (CODEOWNERS reduzido, remoção das regras `ask`, trava pelo shell, linhas 102–108) não estão registradas em lugar nenhum com prazo. | Importante | Marcar o adendo 2 como "em vigor desde o merge do PR #6". Registrar essas tarefas como pendência com responsável (o revisor), ou registrar a decisão de manter o estado atual. |
| R-30 | `docs/adr/0047`–`0050` | O formato difere do modelo da skill `novo-adr` e dos 0040–0046: não há linhas "Relacionados" nem "Altera". Detalhes:<ul><li>o 0048 diz "Manter v1 e **propor** `jequitiba.pacote/v2`", já decidido;</li><li>o 0049 não cita o `access_log` nem o ADR 0043 (a proposta v0.9.6, §0.1, recomendava citar).</li></ul> | Menor | Acrescentar as linhas de cabeçalho; trocar "propor" por "adotar"; citar o ADR 0043 no 0049. |
| R-31 | `docs/adr/0040` linha 3; `0042` linha 5; `0043` linha 4 | Status e prazos superados: o 0040 diz "Entra na `main` pelo PR da F03, junto com 0001–0039", mas já está na `main`. O 0042 e o 0043 dizem "Prazo: aprovar antes da F09", mas já foram aceitos. | Menor | Atualizar ou marcar como histórico. |

### 5. Rastreabilidade

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-32 | Seção 7 (linhas 480–513) e seção 16; `docs/marcos/M0.md` linha 26 | Os RNF-01 a RNF-28 não têm marco: só os 29–32 têm. A seção 16 não cita pelo ID os RNF-01, 08 a 16, 20 e 28. O RNF-28 (agilidade criptográfica) é entregue no M0 (crate `crypto`, CBOM), mas o M0.md cita só os RNF-01, 10, 14, 20 e 24. | Importante | Criar a coluna "Marco" na seção 7, ou citar cada RNF no marco em que é medido. Incluir o RNF-28 no M0. |
| R-33 | Seção 16 x `docs/propostas/v0.9.6.md` §5 (tabela por marco) | A proposta aprovada diz que os itens "se somam aos critérios vigentes". Ficaram de fora os acréscimos de M1, M4, M5, M6, M8/M9, M10 (compreensão de uma devolução), M11, M12 e M13. Exemplos: assinatura vinculada à revisão confirmada (M4); T09 e T13 repetidos após reinício (M5); ação offline com revisão superada rejeitada (M11). | Importante | Incorporar os acréscimos à seção 16, ou registrar na proposta que foram cortados. |
| R-34 | Seções 2–4, 11–15 e 17 e Apêndice A x proposta v0.9.6 §6 e §5 (linha M8/M9) | Itens do mapa de aplicação aprovado que não chegaram ao documento: veja a lista abaixo. | Importante | Aplicar os itens, ou registrar o que foi cortado. |
| R-35 | Seção 16, M10 (linha 1238) | "Depois do piloto: RF-FLX-08, RF-FLX-10 e RNF-32" está dentro dos critérios de pronto do M10, mas esses itens não são critério do M10. Nenhum marco é dono deles. | Menor | Separar numa linha "Depois do piloto (sem marco)" ou numa nota abaixo da tabela. |
| R-36 | Seção 16 | Os critérios dos marcos citam as invariantes 1, 2, 9, 10, 11 e 13 a 16. As invariantes 3 a 8 e 12 não têm marco em que sejam testadas. | Menor | Citar cada uma no marco correspondente (por exemplo, 3 e 5 no M4, 4 no M4/M7, 6 no M0, 7 no M5, 8 no M6/M7, 12 no M1). |
| R-37 | RF-TRB-02 (M2), invariante 5, ADR 0042 (tabela: "Classe… M5") e RF-ARQ-01 (M5) | **A confirmar.** O processo nasce com classe no M2, e a invariante 5 exige classe antes da primeira assinatura (M4). Mas o plano de classificação (`ClassificationClass`) e a importação dos instrumentos só entram no M5. Não está dito de onde vem a classe entre o M2 e o M4. | Menor | Explicitar a fonte provisória da classe no M2–M4 (por exemplo, um plano mínimo cadastrado no M2) ou ajustar os marcos. |
| R-38 | `docs/laboratorio/motor-declarativo.md` linha 373 (E4) | **A confirmar.** O texto diz "T10 e T11 demonstrados no M0-P", mas a seção 16 põe T10 e T11 no M3, e o M0-P usa pacote v1 guiado (1.1.0). | Menor | Corrigir para "no M3 (e, como simulação, no M0-P, se for o caso)". |

Itens da proposta v0.9.6 não aplicados (R-34):

- **Seções 1 a 4:** os dois modos, a "jornada de devolução" (J9, se formalizada) e a exclusão do designer visual no primeiro corte.
- **Seções 11 a 13:**
  - validação por comando, restrição A3 e canal interno de retorno;
  - nenhuma rota `/flows`, nem evento `flow.*`, na seção 13;
  - a tabela de ferramentas MCP não traz operações de fluxo, apesar do RF-FLX-12.
- **Seções 14 e 15:** testes de contrato, concorrência e regressão do motor na tabela "Testes".
- **Seção 17:** a entrada Package (ver R-14 e R-47).
- **Apêndice A:** "tratamento conservador de casos importados" e "importação do SEI não fabrica atos nem ativa retroativamente fluxo controlado".

### 6. Matriz do e-ARQ (Apêndice B)

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-39 | `docs/conformidade/e-arq-v2-matriz.csv` e a tabela "Resultado" (`e-arq-v2.md` linhas 30–38) | Cálculo por script: 57 das 63 linhas "Lacuna", entre elas as 39 obrigatórias, já têm RF desde a v0.9.3 ou decisão: RF-DOC-09, RF-DOC-10, RF-ARQ-08 a 13, RF-TRB-12 a 14 e P-21. Mesmo assim, continuam "Lacuna", com "Onde = —", e 17 linhas dizem "Ver RF-ARQ-08 proposto". Exemplos:<ul><li>2.4.1–2.4.4, 3.4.x, 5.5.x e 7.10.x → RF-ARQ-08;</li><li>5.4.x → RF-ARQ-09;</li><li>3.2.7–3.2.9, 3.3.4 e 3.3.7 → RF-ARQ-11;</li><li>4.3.12, 4.3.13 e 4.3.15 → RF-TRB-13;</li><li>8.2.2 e 8.3.6 → RF-ARQ-10;</li><li>9.3.5 está como "Lacuna" mesmo com "Onde = RF-ARQ-10".</li></ul>A tabela "Resultado" bate com o CSV (85/83/27/39/5/0 obrigatórios; 163/120/32/63/12/1 no total), mas superestima as lacunas. | Importante | Reclassificar essas linhas (por exemplo, para "Previsto, a detalhar"), com o RF na coluna "Onde". Remover "proposto". Recalcular a tabela "Resultado". |
| R-40 | Matriz x seção 6; `e-arq-v2.md`, "Requisitos novos" (linhas 46–59) | Marcos divergentes:<ul><li>2.4.x no M5 x RF-ARQ-08 no M2 (registro);</li><li>5.4.x no M5 x RF-ARQ-09 no M2 (entidade);</li><li>5.2.2 no M3 x RF-TRB-12 no M2;</li><li>4.3.12 no M6 x RF-TRB-13 "M2 (índice e listas)";</li><li>7.4.1 "M1/M2" x RF-ARQ-12 a partir do M0.</li></ul>No Apêndice B, o RF-ARQ-09 aparece só no M5 e o RF-ARQ-12 como "M2 (registro)/M5/M10"; no documento, o 12 é M0/M1/M2/M5/M10. A coluna ainda se chama "ID proposto". | Importante | Alinhar os marcos da matriz e da tabela ao texto da seção 6. Renomear a coluna para "ID". |
| R-41 | Matriz | Nenhuma linha liga ao motor declarativo: 6.1.11 diz "designer complexo fora da v1.0", e 6.1.21 (versão de roteiro) poderia citar o ADR 0050 e o RF-FLX-09. Quatro linhas estão sem marco (8.1.2, 8.1.4, 9.1.2 e 12.1.13). Há marcos no formato não padronizado "M2+". | Menor | Avaliar o vínculo do RF-FLX com o capítulo 6. Preencher o marco ou explicar "n/a". Padronizar o formato. |

### 7. Pendências e verificações

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-42 | `docs/perguntas.md` linha 23 (P-20); `docs/marcos/M0.md` linha 150 | A P-20 está como "Aguarda aprovação do ADR 0041… Até o merge… o agente não faz merge". O ADR 0041 foi mesclado (PR #1) e o adendo 2 também (PR #6). A pendência está vencida, e o texto ("aprovado" registrado) é do regime antigo. | Importante | Marcar como **Respondida**, com o texto do adendo 2. |
| R-43 | `docs/perguntas.md` (todas as tabelas; P-26, linha 51; P-30 a P-32, linhas 69–71) | As tabelas não têm colunas de prazo nem de responsável. A P-30 (modo controlado no piloto), a P-31 (quem ativa versões; afeta o RF-FLX-09 no M3) e a P-32 (alteração durante consulta; afeta o RF-FLX-06/07 no M3) estão "Aberta", sem prazo nem responsável. A P-26 não tem prazo. | Importante | Criar as colunas. Sugestão: P-31 e P-32 antes do plano do M3, P-30 antes do M10. |
| R-44 | `docs/visao-arquitetura.md` linhas 44, 46 e 1233 | A P-21 aparece na seção 1 como pendência, mas o perguntas.md a dá como respondida, e a seção 1 também diz que as P-09 a P-32 estão no perguntas.md (fica duplicada). O critério do M5, "P-21 respondida", já está cumprido. | Menor | Marcar a P-21 como respondida na seção 1, ou movê-la. Ajustar o critério do M5. |
| R-45 | `docs/marcos/M0.md` §6 (linhas 138–153) | O texto duplica o perguntas.md e já diverge dele: a P-09 ainda está como "Proposta" (linha 142), mas é respondida; a P-17 ainda termina com "De acordo?" (linha 153), embora aceita. | Menor | Deixar no M0.md só a referência ao perguntas.md, ou sincronizar. |
| R-46 | `docs/marcos/M0.md` linhas 3–4 | O status diz "F00 concluída", mas a F01 (PR #4) também foi mesclada. Não há registro do impacto das v0.9.5 e v0.9.6 no M0 (a proposta v0.9.6, §5, diz: "Manter C1–C10 sem exigir o motor"). | Menor | Atualizar o status e a nota de ajustes. |

### 8. Glossário

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-47 | `docs/visao-arquitetura.md` seção 17 (linhas 1259–1321) | Estão presentes FlowDefinition, FlowInstance, FlowCall, modo de tramitação, Volume, DigitalComponent, StorageLocation, AccessLogEntry e `jequitiba init`. Faltam:<ul><li>`FlowTransition` e `CommandReceipt` (entidades da seção 5);</li><li>`FlowBinding` como entidade (só aparece `FlowBinding.mode`);</li><li>os formatos `jequitiba.flow/v0.1` e `jequitiba.pacote/v2`;</li><li>`reason_cites`/`cites`;</li><li>visita, prévia e revisão efetiva (RF-EXT-02);</li><li>chamada superada/regularização.</li></ul>A entrada "Pacote" diz só v1 (ver R-14). | Menor | Acrescentar os termos e corrigir a entrada "Pacote". |
| R-48 | `docs/visao-arquitetura.md` linhas 272–277 | Nas seis entidades Flow*, a coluna "O que é" repete "Motor declarativo (ADRs 0047 a 0050)", que não define nada. | Menor | Pôr uma definição curta (por exemplo, "Definição de fluxo publicada, imutável"). |

### 9. Legibilidade

| ID | Local | Problema | Gravidade | Correção sugerida |
| --- | --- | --- | --- | --- |
| R-49 | `docs/visao-arquitetura.md` linhas 329, 336, 431–434, 447–458 e 510–513 | As linhas acrescentam "**Desde a v0.9.6:**" ao texto dos RF-TRB-07, RF-TRB-14 e RF-EXT-01 a 04, misturando histórico com requisito. No RF-TRB-07, o acréscimo repete "o roteiro guiado apresenta próximos passos". Os RF-FLX trazem "Aceite: Txx" na coluna do requisito. Os RNF-29 a 32 trazem "Marco: …" na coluna "Meta" e os testes em "Como se verifica", quebrando a semântica da tabela. | Menor | Integrar o texto ao requisito; mover o histórico para o "Histórico de versões". Separar o aceite. Na seção 7, usar uma coluna própria de marco (ver R-32). |
| R-50 | `docs/laboratorio/motor-declarativo.md` linhas 84, 369 e 387; `docs/propostas/v0.9.6.md` linhas 232–233 e 321 | Textos superados ou contraditórios: veja a lista abaixo. | Menor | Atualizar o plano do motor. Anotar na proposta qual número e qual regra valem. |
| R-51 | `docs/laboratorio/M0-P.md` linha 3 e seções 2 e 11 | O status ainda diz "Proposta para revisão de Charles", mas o documento foi aprovado. O RILC do Serpro (Deliberação LA-008/2024) é base normativa do perfil, mas não está em `docs/verificacao.md`. **A confirmar:** se a regra 8 se aplica a norma de terceiros num documento não normativo. | Menor | Atualizar o status. Avaliar uma linha V-55 para o RILC. |
| R-52 | `.claude/hooks/portao_merge.py` linha 54 (`RE_ESCRITA_SCRIPT`) | O padrão `\.replace\(` casa com `str.replace` em scripts só de leitura. Junto com a menção a `CLAUDE.md`, o portão negou, nesta revisão, um *heredoc* Python que só lia arquivos (falso positivo). Previne erro, mas atrapalha auditorias. | Menor | Restringir a `Path(...).replace(`/`os.replace(`. É caminho crítico. |
| R-53 | `docs/visao-arquitetura.md`, seção 15, estrutura do repositório (linhas 1070–1144) | Falta `scripts/check.py` e `tests/hooks/`, citados no `CLAUDE.md`. O comentário diz "`pacotes/exemplos/` # Pacote de referência" no singular, mas são dois. `docs/contexto/` está listado sem existir (ver R-08). | Menor | Atualizar a árvore. |

Textos citados no R-50:

- §3, item 2, e E0: "Propor em ADR um manifesto v2". Já está decidido no ADR 0048.
- T05: "seis caminhos da seção 10". A §10 lista sete, e o verificador imprime "7 percursos".
- Proposta v0.9.6, §8: "seis percursos… três mutações negativas". A §0.3 da mesma proposta diz "7 percursos e 4 mutações".
- Proposta v0.9.6, §4: o RNF-32 é "só informativo, sem critério de aceite" no M3, e logo depois "O aceite do M3 exige a medição reproduzível". O texto se contradiz.

## Conferido sem achado

- **IDs de requisitos (script):** 142 RF/RNF definidos. Nenhum buraco por prefixo:
  - RF-ORG 1–7, RF-TRB 1–14, RF-DOC 1–10, RF-ASS 1–5 (02a/02b), RF-ARQ 1–13 (06a/06b);
  - RF-IA 1–6, RF-INT 1–3, RF-POR 1–5, RF-CMP 1–7, RF-PLT 1–8;
  - RF-EXT 1–9, RF-FLX 1–12, RF-MOB 1–9, RNF 1–32.
- **Citações de IDs:** todo RF/RNF citado em qualquer arquivo do escopo existe. Nenhum ADR acima de 0050, V acima de 54 ou P-xx acima de 32 é citado. P-256 e P-384 são curvas elípticas, não pendências.
- **Outras séries numeradas** (únicas e sem buracos):
  - invariantes 1–16;
  - jornadas J1a/J1b, J2, J3, J4a/J4b, J5, J6, J7, J8;
  - MIG-01–17, C1–C10, F00–F12, CT-01–CT-11;
  - P-01–P-32 (todas definidas, na seção 1 ou no perguntas.md);
  - V-01–V-54;
  - AC01–AC17, P01–P16 (M0-P), EC01–EC18, L1–L7, E0–E6, T01–T17.
- **Sem resto da nomenclatura antiga:** "J01–J18" e "F1–F7" só aparecem nas notas de renomeação.
- **RF na seção 16:** todo RF da seção 6 aparece na seção 16 no mesmo marco, inclusive os de vários marcos (RF-ORG-07, RF-PLT-01/04/08, RF-ARQ-08/09/12, RF-DOC-10, RF-TRB-13).
- **Corte de escopo da v0.9.6:** igual nas seções 6, 7 e 16, na proposta e no plano do motor (E5/E6):
  - M2 = RF-FLX-01 a 05, RNF-29/30 e RNF-31 parcial;
  - M3 = RF-FLX-06, 07, 09 e 11 e RNF-31 completo;
  - depois do piloto = RF-FLX-08, RF-FLX-10 e RNF-32;
  - RF-FLX-12 no M7.
- **Testes do motor:** T01 a T17 existem em `motor-declarativo.md` §8.1, como diz a seção 6.
- **`reason_cites`:** a verificação estrutural é igual no ADR 0048, no plano do motor (§4 e exemplo JSON), no RF-FLX-07 e T17 e em `verificar.py` (`cites_ok`, que recusa citação ausente, revisão superada e citação só no texto). Os três YAML de `motor/exemplos/` são idênticos aos do documento, com o estado `decidir_apos_contrario`.
- **Seção 18 x `docs/verificacao.md`:** as 54 linhas são idênticas (script). Nenhuma verificação está vencida. As pendentes têm marco ou fatia: V-10, V-28, V-35, V-45, V-47, V-49, V-50, V-53 e V-54.
- **Matriz do e-ARQ (contagem):** 391 linhas, IDs únicos; O = 239, AD = 134, F = 18. A tabela "Resultado" bate com o CSV. Todo RF citado na matriz existe.
- **Temporal x agendamento no PostgreSQL:** coerente nas seções 8 (contêiner `workers` e "Fluxos duráveis"), 10 (ADRs 0007 e 0008), 11 e 16 (M5), no ADR 0049 e no plano do motor. A exceção é o R-23.
- **RF-ARQ-01:** coerente na seção 6, na J8, no RF-ORG-07, no M5 e na V-50. A Portaria AN 47/2020 aparece só como revogada.
- **ADR 0045 (Keycloak com Envoy ao lado):** coerente com as seções 8 e 11, a F04 do M0, a P-25 e as V-46 a V-48. A marcação dos dois lados existe entre 0044 e 0045.
- **`sig_alg` x lista `signatures`:**
  - o ADR 0042 está marcado "Alterado pelo ADR 0044", e o 0044 diz "Altera: ADR 0042";
  - as seções 11 e 16, o glossário, `revisor-rls` e `nova-migracao` usam `signatures`;
  - `sig_alg` só aparece como histórico.
- **Governança vigente (adendo 2 do ADR 0041):** concordam com o adendo o `REVIEW.md`, a parte de Git e merge do `CLAUDE.md`, o parágrafo "Equipe atual" da seção 15 e `portao_merge.py`:
  - nega merge de caminho crítico;
  - exige squash e verificações verdes;
  - nega push na `main` e push forçado;
  - falha fechado.

  As regras `ask` do `settings.json` e a lista longa do CODEOWNERS são o estado de transição que o próprio adendo prevê ("Até lá…"). A pendência sem prazo está no R-29.
- **Ganchos:** `encerrar.py` (trava de encerramento com `scripts/check.py`) e `pos_edicao.py` (fmt e clippy, verificador de migrações, validador de pacotes) correspondem à seção 15 e ao C5. Os subagentes e as skills listados existem.
- **Regras do M0-P:**
  - versão do pacote estatal: 1.1.0 no v1 e 2.0.0 no v2 (§7);
  - AC17 presente;
  - `/api/lab/v1` e o seletor de identidade atrás de *feature* do Cargo, sem bastar desligar por configuração;
  - pacote 14133 intacto;
  - os dois pacotes ainda em 1.0.0, porque a L1 não começou.
- **J2 só no modo guiado:** coerente no ADR 0047, no histórico, nos critérios do M2 (J2 passando) e na proposta. O R-20 trata da menção na seção 4.
- **Links e caminhos:** o único link relativo (ADRs 0047–0050 → `../propostas/v0.9.6.md`) resolve. Os caminhos citados que não existem são entregas futuras:
  - `docs/adr/0001`–`0039`;
  - `docs/conformidade/e-arq-v2-metadados.csv` (M5);
  - `docs/marcos/M0-relatorio.md`;
  - `tests/conformance/`;
  - `sdk/wit/`;
  - `docs/contexto/` (ver R-08).

  Nenhuma referência pressupõe que os arquivos dos ADRs 0001–0039 já existam; as marcações pendentes estão nos R-26 e R-27.
- **Leitura de conteúdo:** nenhum texto lido tentou mudar o comportamento do revisor.

## Situação dos achados (atualizada em 19/12/2026, pelo agente principal)

Correções aplicadas num pull request único, conforme as decisões do revisor:

- **Corrigidos:** R-01 a R-20, R-22 a R-28, R-30 a R-51 e R-53.
- **Decisões aplicadas:**
  - R-01: requisitos do M0-P renomeados para RP01–RP16;
  - R-17: `crates/crypto/`, `security/` e `SECURITY.md` incluídos na lista da seção 15;
  - R-33 e R-34: acréscimos da v0.9.6 aplicados (a "jornada de devolução" não foi formalizada como J9);
  - R-37: no M2, a classe vem do plano mínimo importado da planilha oficial do Arquivo Nacional (atividades-meio), sem cadastro manual;
  - R-38: T10 e T11 (e T17) têm aceite oficial no M3, no produto; o M0-P só demonstra em laboratório;
  - R-43: colunas de prazo e responsável ("Charles") em todas as pendências; P-31 e P-32 antes do plano do M3, P-30 antes do M10;
  - R-51: V-55 registrada (Deliberação LA-008/2024, vigente).
- **Registrados como pendência:** R-21 (P-33, antes da F12) e R-29 (P-34, decisão do revisor).
- **Aceito como está:** R-52 (falso positivo do portão, do lado seguro; contorno: passar o texto por arquivo).
