# Jequitibá · Motor declarativo de processos e regras de negócio

**Especificação técnica v0.1 · 19/12/2026 · Proposta para revisão**  
Local: `docs/laboratorio/motor-declarativo.md`. Base de integração: proposta v0.9.6 (`docs/propostas/v0.9.6.md`, ADRs 0047 a 0050), sobre a visão v0.9.5. Esta especificação não altera os ADRs vigentes.

**Revisão de 19/12/2026** (pedido do revisor):

- **Nomes:** as etapas do cenário são EC01 a EC18 (antes J01 a J18); as fases do M0-P são L1 a L7; as entregas do motor continuam E0 a E6.
- **Corte aprovado para a v0.9.6:** E5 (parte de auditoria) e E6 (parte de migração e desempenho), com os testes T12, T14 (parte de migração) e T16, ficam para depois do piloto. Os critérios permanecem aqui como referência futura.
- **Linguagem:** novo campo `reason_cites`.
- **Exemplos:** a contratação ganhou o estado `decidir_apos_contrario`.
- **Material versionado:** arquivos em `docs/laboratorio/motor/`.

## 1. Decisão de produto

O motor responde a quatro perguntas para cada ação solicitada. Em que etapa estamos? Quem pode agir? Quais fatos e documentos sustentam a ação? Qual tarefa ou resultado deve surgir em seguida?

**Primeira demonstração.** Uma equipe envia um TR à consultoria jurídica. O parecer solicita ajustes. Planejamento corrige o documento, explica as alterações e envia nova consulta. A autoridade recebe o parecer relativo à versão corrigida. Em outro momento, a auditoria abre um processo próprio para verificar a providência. Um retorno atrasado da primeira consulta não pode liberar a contratação nem substituir o segundo parecer.

| Decisão | Consequência |
|---|---|
| Manter o roteiro guiado do RF-TRB-07 | As etapas sugeridas continuam permitindo salto justificado conforme o exemplo atual. Instalar uma nova versão de software não transforma sugestões em bloqueios |
| Criar o modo controlado por adesão | Somente uma definição publicada, vinculada ao tipo e ativada pelo órgão, restringe transições. A interface deve identificar o modo antes da autuação |
| Executar regras puras sobre fatos tipados | O pacote declara condições de negócio. A aplicação determina a origem dos dados e a política autoriza a ação |
| Separar processo, execução e tarefa | Um processo conserva seu histórico documental, uma execução fixa a definição e uma tarefa atribui trabalho a uma pessoa |
| Tratar consulta e fiscalização de formas diferentes | A contratação aguarda a consulta vinculada. Auditoria pode prosseguir de forma independente, com acesso expressamente concedido |

### Escopo e evolução

A v0.1 aceita tarefas humanas, decisões por eventos nomeados, validações, devoluções, prazos, chamadas de processos do mesmo órgão e resultados terminais. Uma instância tem um único estado ativo. Diversas instâncias podem tramitar simultaneamente. A v0.1 não oferece transações distribuídas, scripts em YAML, execução de código do publicador, modelador gráfico, importação BPMN ou decisão jurídica automática.

A próxima versão poderá incluir espera por documento integrada ao RF-TRB-14, divisão em ramos e reunião. A seção 9 define condições para essa evolução. Qualquer adoção como fluxo obrigatório precisa de decisão arquitetural registrada antes de entrar na linha principal.

## 2. Arquitetura

```mermaid
flowchart TD
    P["Pacote em revisão"] --> V["Validador e compilador"]
    V --> R["Registro de versões publicadas"]
    U["Caixa e painel do processo"] --> C["Comandos no núcleo Rust"]
    C --> A["Autorização e segregação"]
    A --> S["Serviço de aplicação"]
    R --> S
    S --> D["Avaliador determinístico"]
    D --> S
    S --> B["PostgreSQL com RLS"]
    B --> O["Outbox e agendamentos"]
    O --> W["Workers"]
    W --> C
```

O motor fica no monólito modular Rust/Axum. Não criar serviço de workflow separado no M0-P. Usar as entidades existentes de `work`, documentos, autorização e auditoria. Os nomes abaixo são fronteiras propostas, sem pressupor que os módulos já existam.

| Componente | Responsabilidade | Restrição |
|---|---|---|
| Registro de definições | Instalar, validar, publicar, habilitar e retirar versões por órgão e tipo | Versões publicadas não admitem edição |
| Compilador | Converter YAML em representação intermediária tipada, ligar referências e emitir diagnósticos | Sem execução de expressões livres ou acesso externo |
| Avaliador | Receber definição, estado, evento e fatos e produzir impedimentos ou plano de efeitos | Sem SQL, relógio implícito, rede, arquivos ou geração de IDs |
| Serviço de aplicação | Validar contexto, carregar fatos autorizados, conferir revisões e aplicar efeitos | Único caminho para alterar o estado controlado |
| Plataforma | Aplicar Cedar, RLS, alçadas, bloqueio A3 e validações documentais | Regra declarativa nunca concede permissão |
| Workers | Entregar retornos, alertas e notificações com repetição segura | Nunca substituir uma decisão humana |
| Projeções | Mostrar pendências, histórico, justificativas e próxima ação | Omitir fatos e documentos sem acesso, inclusive nos motivos de bloqueio |

Nos marcos M2–M4, prazos usam agendamentos transacionais do PostgreSQL e trabalhadores com `SKIP LOCKED`. Se o plano M5 avançar, Temporal poderá controlar esperas duráveis por meio de um adaptador. O estado de negócio permanece no PostgreSQL. Mensagens, sinais, histórico externo e logs operacionais transportam apenas identificadores. Não duplicar a máquina de estados em Temporal e no núcleo.

### 2.1. Contrato interno proposto

```rust
fn evaluate(
    definition: &CompiledFlow,
    snapshot: &InstanceSnapshot,
    event: &RequestedEvent,
    facts: &ValidatedFacts,
) -> Result<TransitionPlan, Vec<Blocker>>;
```

O plano descreve origem, destino, regra aplicada, fatos referenciados, documentos exigidos, ações humanas e efeitos solicitados. Ele não autoriza gravação por si só. A aplicação confere o plano com as políticas efetivas e a revisão transacional. Para a mesma entrada normalizada e mesma versão do avaliador, o resultado ordenado deve ser idêntico.

## 3. Empacotamento e publicação

O [esquema atual](https://github.com/charlesmmorais/jequitiba/blob/bb80a05d36194d885a393e0e2658b01c107276f3/sdk/esquema/pacote.schema.json) fecha as propriedades de `contents`. O [validador](https://github.com/charlesmmorais/jequitiba/blob/bb80a05d36194d885a393e0e2658b01c107276f3/sdk/esquema/validar_pacote.py) interpreta `workflows` como roteiros com `phases` e `steps`. Os YAML da seção 6 são propostas de outro formato. Não os colocar em `contents.workflows` do pacote v1.

1. **Laboratório.** Manter arquivos avulsos com `format: jequitiba.flow/v0.1`. Carregar apenas as três definições do diretório de teste.
2. **Integração.** Propor em ADR um manifesto `jequitiba.pacote/v2` com `contents.process_definitions`, lista de caminhos relativos. Continuar lendo v1 sem alterar sua semântica. Um leitor incompatível deve recusar v2 explicitamente.
3. **Vinculação.** Na instalação, resolver o tipo de processo, papéis locais, campos, documentos, calendário, dependências e política de cada evento. Apresentar diferenças e o impacto antes da ativação.
4. **Publicação.** Salvar texto original, representação compilada, digest com algoritmo, identidade do publicador, data, versão do compilador e dependências exatas. Publicação não ativa automaticamente o fluxo.
5. **Ativação.** Um administrador autorizado escolhe uma versão por tipo de processo e órgão. Novos casos fixam essa versão. Se a definição exigida estiver indisponível, impedir início e explicar a causa. Nunca rebaixar silenciosamente para roteiro guiado.

### 3.1. Ciclo de vida

`draft → validated → published → retired`. Apenas rascunhos podem mudar. Alteração após validação exige novo rascunho ou retorno explícito a rascunho antes de publicar. Versão retirada não inicia novos casos independentes. Manter dependências fixadas para chamadas de execuções antigas. Uma suspensão emergencial bloqueia novas ações afetadas, inclusive chamadas, e abre tarefa de regularização.

A configuração local do órgão é compilada junto com a definição e recebe revisão própria. Antes de migrar uma execução, simular o mapeamento de estado, tarefas, documentos, prazos e chamadas. A primeira versão proíbe migração com chamada em aberto. Exigir decisão motivada, comparação antes/depois e transação única por caso. Mudanças de atribuição ou autorização de uma pessoa têm efeito na próxima ação mesmo em fluxo antigo.

## 4. Linguagem de definição v0.1

O arquivo contém um mapa YAML com chaves textuais únicas. Usar o subconjunto compatível com JSON e identificadores em inglês para os campos estruturais. Os identificadores do negócio podem usar português sem acentos. Rótulos e explicações em português ficam no catálogo do pacote.

| Campo | Tipo e regra |
|---|---|
| `format`, `id`, `version` | Formato literal, ID estável e versão exata como texto. Referências não aceitam intervalos |
| `start`, `states` | Chave de entrada existente e mapa de estados. Cada estado deve ser alcançável e ter caminho estrutural até algum terminal |
| `inputs`, `outputs` | Listas opcionais de tipos documentais importados e publicados pelo processo chamado. Ausência equivale a lista vazia |
| `rules` | Mapa de predicados nomeados. No perfil inicial cada regra tem uma lista `all` não vazia |
| `type: task` | Requer `role`, `due_days` inteiro positivo e `events` não vazio. Atribuição nominal ocorre no servidor |
| `separate_from` | O executor deve diferir dos responsáveis que concluíram a tarefa indicada no ciclo relevante. Ausência de histórico exigido bloqueia a decisão |
| `type: call` | Requer `flow`, `version`, `inputs` e mapa completo de eventos de retorno. Sem transição manual |
| `type: end` | Estado final sem saídas. A chave do estado é o código de resultado para a chamada de origem |
| `events.<nome>.to` | Destino único para o par estado e evento. Não há regra de prioridade ou escolha implícita |
| `guard`, `requires` | Regra opcional e lista de documentos exigidos. Se ambos existirem, os dois devem passar |
| `reason`, `a3` | Booleanos opcionais. O valor verdadeiro adiciona uma exigência. A ausência não reduz proteções da plataforma |
| `reason_cites` | Lista opcional de tipos documentais que a motivação **deve citar**. Exige `reason: true`, e cada tipo citado precisa estar em `requires`. A verificação é **estrutural**: o comando traz `cites` com tipo e revisão, e o servidor confere que a revisão citada é a mesma exigida em `requires`. Nunca busca a citação no texto da motivação. Citação ausente ou de revisão superada é recusada |

**Limites propostos para o laboratório.** Até 64 KiB por definição, 100 estados, 500 transições, 100 regras, 32 comparações por regra e 8 níveis de chamadas. Rejeitar campos desconhecidos, múltiplos documentos por arquivo, chaves repetidas, âncoras, aliases, tags explícitas e inclusão de arquivos. Identificadores seguem `^[a-z][a-z0-9_]{0,63}$`. Rejeitar dependência circular entre definições. Permitir retorno a tarefa humana, nunca um ciclo formado apenas por ações automáticas.

### 4.1. Fatos e regras

Cada comparação contém `field` e exatamente um operador. `eq` compara valores escalares de mesmo tipo. `gt` compara inteiros. A linguagem não converte texto em número nem aceita booleano como inteiro. Valores monetários usam centavos de real em inteiro de 64 bits com verificação de limites. O comando do cliente não pode informar o resultado de uma regra.

| Fato | Tipo | Fonte autorizada no exemplo |
|---|---|---|
| pesquisa_revisada | booleano | Revisão confirmada da memória de preços vigente |
| estimativa_centavos | inteiro | Memória de cálculo homologada para o cenário de teste |
| pendencias | inteiro não negativo | Quantidade de impedimentos abertos no processo atual. Recomendações consultivas não viram veto automático |
| evidencias_validas | inteiro não negativo | Evidências aceitas e ainda vigentes para o achado em exame |

**Resultado da regra.** Avaliar todas as comparações em ordem. Se faltar fato, houver tipo inválido ou fonte vencida, retornar `FACT_UNAVAILABLE`. Caso contrário, qualquer comparação falsa produz `GUARD_FAILED`. Somente a conjunção verdadeira permite prosseguir. Fornecer o campo e a providência quando o usuário puder conhecê-los. O cálculo detalhado permanece no domínio que produziu o fato.

A revisão de um documento altera a validade dos fatos e pareceres que dependem dele. A operação de autorizar deve conferir a identidade exata das versões analisadas. Se o TR mudou após o parecer, bloquear a autorização, permitir devolução e abrir nova consulta após o ajuste. A verificação vale mesmo que a regra `apto` continue verdadeira.

### 4.2. Diagnósticos do compilador

| Código | Exemplo | Correção |
|---|---|---|
| DEF001 | Evento aponta para estado inexistente | Exibir arquivo, linha e caminho do destino |
| DEF002 | Estado sem entrada possível ou sem saída até terminal | Informar estados afetados e ligação ausente |
| DEF003 | Campo, papel, documento ou regra não resolvido | Solicitar vínculo ou correção do pacote |
| DEF004 | Retorno de subprocesso não tratado | Listar os códigos finais faltantes ou excedentes |
| DEF005 | Chamada circular ou limite excedido | Mostrar cadeia de dependência ou limite aplicável |
| DEF006 | Segregação referencia etapa que pode ser pulada | Exigir etapa anterior em todos os caminhos até a decisão |
| DEF007 | Campo desconhecido ou tipo ambíguo | Rejeitar a definição sem iniciar gravação parcial |

## 5. Semântica da execução

### 5.1. Como uma transição é confirmada

1. Derivar órgão, identidade, canal e sessão no servidor. Autorizar a leitura e a ação antes de retornar qualquer dado, inclusive resposta de tentativa anterior.
2. Localizar a chave de idempotência no escopo do órgão, ator, instância e operação. Mesma chave e mesmo corpo retornam resultado já confirmado. Corpo diferente produz conflito.
3. Bloquear a linha da instância, comparar a revisão esperada e confirmar a tarefa ativa. Ler e proteger as revisões dos fatos e dos documentos usados na decisão contra alteração concorrente.
4. Resolver o evento na versão fixada. Aplicar regras da plataforma, delegação, alçada, segregação, restrição de canal e exigências do pacote. Exigir justificativa não vazia quando configurada.
5. Avaliar regras e vínculos de documentos. Se algum requisito falhar, não fechar a tarefa. Retornar código estável e ação corretiva autorizada.
6. Gravar a transição, nova revisão, conclusão da tarefa, próximo trabalho, auditoria e outbox na mesma transação. Confirmar antes de produzir notificações. Negativas de acesso seguem a trilha separada do núcleo.
7. Ao atingir terminal, registrar o resultado e encerrar a execução. Isso não arquiva o processo automaticamente. Se houver chamada de origem, enfileirar identificador de retorno.

**Autoria.** Para uma ação A3, exigir sessão humana elegível no canal permitido pela plataforma, UI ou mobile neste recorte. IA, MCP, extensões e workers não praticam esses atos. Um parecer sugerido por IA pode ser revisto pela pessoa e exige decisão humana em comando distinto com a origem registrada. Uma regra verdadeira nunca equivale a aprovação.

### 5.2. Prazos, devoluções e falhas

O prazo é calculado ao entrar na tarefa, em dias úteis no calendário e fuso do órgão. Os números dos exemplos são parâmetros fictícios de teste. O perfil de laboratório exclui o dia inicial e inclui o vencimento. Guardar versão do calendário, instante inicial e vencimento. Um atraso gera aviso e escalonamento ao gestor, sem aprovar ou negar. Reentrada gera nova tarefa e novo prazo, preservando o histórico da anterior.

Se não houver titular elegível, criar pendência de distribuição para o responsável da unidade e indicar o bloqueio. Não escolher automaticamente alguém impedido. Em chamadas externas ao fluxo principal, atribuir acompanhamento ao titular do processo de origem. Cancelamento ou suspensão requer política específica, motivo e trilha. Retornos após cancelamento ficam registrados sem reabrir a instância.

### 5.3. Contrato entre processos

- **Consulta vinculada.** Entrar em `consultar` cria uma chamada única para a visita ao estado e uma instância jurídica com as revisões exatas do TR e da minuta. Resolver acesso de forma explícita. Se faltar acesso, sinalizar o impedimento e não copiar documentos.
- **Resposta.** O processo jurídico devolve código terminal e referência autorizada à revisão do parecer. A aplicação valida órgão, chamada, versão, estado, entradas e resultado. Somente o serviço interno pode aplicar um evento de retorno.
- **Reconsulta.** A nova visita a `consultar` cria outro identificador. Retorno repetido é inócuo. Retorno superado fica no histórico, sem substituir parecer nem consumir uma espera mais recente.
- **Auditoria independente.** O auditor abre novo processo e registra vínculo de objeto examinado sem bloquear a contratação. O acesso ao caso de origem depende das políticas daquele caso. Uma contestação reabre a análise do achado, sem alterar documentos da contratação.

## 6. Três definições YAML

Os exemplos são dados sintéticos do motor proposto. Os prazos, papéis e decisões ilustram um perfil organizacional. Não constituem rito normativo obrigatório. As versões abaixo coincidem com os arquivos avulsos do pacote de exemplos.

### 6.1. Contratação de TIC · instrução até a decisão

Recorte do M0-P, etapas EC04 a EC08. O exemplo pressupõe demanda autorizada e escolhe uma rota que inclui consulta jurídica. A conclusão `autorizada` libera a preparação da fase seguinte. Não representa assinatura de contrato. A pesquisa de R$ 288.000,00 é lida como 28.800.000 centavos.

```yaml
format: jequitiba.flow/v0.1
id: contratacao
version: "0.1.0"
start: preparar
rules:
  apto:
    all:
      - {field: pesquisa_revisada, eq: true}
      - {field: estimativa_centavos, gt: 0}
      - {field: pendencias, eq: 0}
states:
  preparar:
    type: task
    role: planejamento
    due_days: 5
    events:
      enviar: {to: consultar, requires: [etp, pesquisa, tr, minuta], guard: apto}
  consultar:
    type: call
    flow: juridico
    version: "0.1.0"
    inputs: [tr, minuta]
    events:
      favoravel: {to: decidir}
      ajustar: {to: corrigir}
      contrario: {to: decidir_apos_contrario}
  corrigir:
    type: task
    role: planejamento
    due_days: 3
    events:
      revisar: {to: preparar, requires: [resposta, tr], reason: true}
  decidir:
    type: task
    role: autoridade
    due_days: 2
    separate_from: preparar
    events:
      autorizar: {to: autorizada, requires: [parecer, tr, minuta], guard: apto, a3: true, reason: true}
      devolver: {to: corrigir, reason: true}
      negar: {to: encerrada, reason: true, a3: true}
  decidir_apos_contrario:
    type: task
    role: autoridade
    due_days: 2
    separate_from: preparar
    events:
      autorizar: {to: autorizada, requires: [parecer, tr, minuta], guard: apto, a3: true, reason: true, reason_cites: [parecer]}
      devolver: {to: corrigir, requires: [parecer], reason: true, reason_cites: [parecer]}
      negar: {to: encerrada, requires: [parecer], reason: true, reason_cites: [parecer], a3: true}
  autorizada: {type: end}
  encerrada: {type: end}
```

**Cenário de teste.** Com pesquisa revisada, estimativa positiva e zero impedimentos, enviar para análise. O primeiro resultado exige ajustes. Após resposta e revisão, a nova consulta pode ser favorável. A autoridade deve ser diferente de quem concluiu a preparação. **Parecer contrário leva ao estado `decidir_apos_contrario`, em que autorizar, devolver ou negar exigem motivação que cite o parecer (`reason_cites: [parecer]`)**, respeitando impedimentos institucionais independentes.

### 6.2. Consultoria jurídica · parecer com revisão

A instância recebe documentos por referência. A chefia pode devolver a minuta de parecer para revisão interna, recomendar ajuste da contratação ou concluir com manifestação favorável ou contrária. O documento final deve corresponder ao resultado escolhido.

```yaml
format: jequitiba.flow/v0.1
id: juridico
version: "0.1.0"
start: analisar
inputs: [tr, minuta]
outputs: [parecer]
states:
  analisar:
    type: task
    role: advogado
    due_days: 5
    events:
      submeter: {to: revisar, requires: [tr, minuta, parecer]}
  revisar:
    type: task
    role: chefia_juridica
    separate_from: analisar
    due_days: 2
    events:
      refazer: {to: analisar, reason: true}
      aprovar: {to: favoravel, requires: [parecer], a3: true}
      recomendar: {to: ajustar, requires: [parecer], reason: true, a3: true}
      ressalvar: {to: contrario, requires: [parecer], reason: true, a3: true}
  favoravel: {type: end}
  ajustar: {type: end}
  contrario: {type: end}
```

**Cenário de teste.** O advogado submete parecer. A chefia devolve para refazer. Após nova submissão, a chefia confirma o resultado. A tentativa do próprio autor de concluir a revisão deve ser recusada, mesmo que acumule os dois papéis.

### 6.3. Auditoria interna · acompanhamento de um achado

O caso demonstra um achado por execução. Para vários achados, criar instâncias independentes vinculadas ao trabalho de auditoria e consolidar os resultados em uma projeção. A ausência de achados segue caminho próprio com relatório e motivo.

```yaml
format: jequitiba.flow/v0.1
id: auditoria
version: "0.1.0"
start: examinar
rules:
  comprovado:
    all:
      - {field: evidencias_validas, gt: 0}
      - {field: pendencias, eq: 0}
states:
  examinar:
    type: task
    role: auditor
    due_days: 10
    events:
      apontar: {to: responder, requires: [achado, evidencia]}
      sem_achados: {to: concluida, requires: [relatorio], reason: true, a3: true}
  responder:
    type: task
    role: gestor_auditado
    due_days: 5
    events:
      propor: {to: monitorar, requires: [plano, manifestacao]}
      contestar: {to: examinar, requires: [manifestacao], reason: true}
  monitorar:
    type: task
    role: auditor
    separate_from: responder
    due_days: 15
    events:
      complementar: {to: responder, reason: true}
      verificar: {to: concluir, requires: [evidencia_execucao], guard: comprovado}
  concluir:
    type: task
    role: chefia_auditoria
    separate_from: monitorar
    due_days: 2
    events:
      devolver: {to: monitorar, reason: true}
      aprovar: {to: concluida, requires: [relatorio], guard: comprovado, a3: true}
  concluida: {type: end}
```

**Cenário de teste.** O gestor contesta o apontamento e o auditor reexamina. Mantido o achado, o gestor apresenta plano e manifestação. O auditor exige evidência de execução antes de concluir. O gestor auditado não pode verificar a própria providência. A chefia só encerra após conferir o relatório e a situação atual das evidências.

## 7. Persistência e API

### 7.1. Registros mínimos

| Registro proposto | Dados e restrições |
|---|---|
| flow_definition | Órgão, nome, versão, revisão local, fonte, digest, compilador, estado e data de publicação. Identidade publicada única |
| flow_binding | Órgão, tipo de processo, modo, definição ativa, calendário e mapeamento de papéis. Uma configuração vigente por tipo |
| flow_instance | Órgão, caso, definição fixada, estado, número da visita, revisão, situação e titular. Uma raiz ativa por caso no laboratório |
| flow_transition | Instância, sequência, evento, origem, destino, ator, canal, fundamento, referências de fatos e peças, correlação. Sequência única por instância |
| flow_call | Origem, estado e visita, filho, entradas, saída e situação. Uma chamada por visita e um único resultado aplicado |
| command_receipt | Escopo, chave, resumo do pedido e referência do resultado. Unicidade garantida no banco |

Reaproveitar `Task`, `Deadline`, `AuditEvent`, `access_log` e outbox do núcleo. Não criar cadastros paralelos de pessoas ou documentos. Todas as relações de negócio incluem o órgão nas chaves estrangeiras e usam RLS. O papel da aplicação não pode ignorar RLS. O contexto é limitado à transação. Dados de negócio sensíveis seguem o regime de proteção das peças originais.

### 7.2. Interfaces candidatas

| Operação | Entrada | Resultado |
|---|---|---|
| POST /flow-definitions/validate | Fonte e perfil local | Diagnósticos, dependências e grafo sem ativação |
| POST /flow-definitions/{id}/publish | Revisão validada e fundamento | Versão imutável |
| PUT /process-types/{id}/flow | Modo e versão permitida | Prévia e confirmação da ativação administrativa |
| POST /cases/{id}/flows | Tipo, revisão do caso e chave idempotente | Instância e primeira tarefa |
| GET /flows/{id}/actions | Sessão atual | Ações possíveis e impedimentos visíveis |
| POST /flows/{id}/preview | Evento e revisões | Resultado simulado, sem gravação ou reserva de direitos |
| POST /flows/{id}/events | Evento, motivo, revisão, referências e chave idempotente | Transição confirmada ou diagnóstico |
| GET /flows/{id}/history | Escopo de acesso | Linha do tempo filtrada por política |

Exemplo de comando enviado pela interface autenticada. O servidor resolve o papel, o canal e os fatos. O cliente não declara que é autoridade.

```json
{
  "event": "autorizar",
  "expected_revision": 12,
  "reason": "O TR revisado incorporou o critério de medição examinado no segundo parecer.",
  "documents": {"tr": "tr-v2", "minuta": "minuta-v2", "parecer": "parecer-02"},
  "cites": {"parecer": "parecer-02"},
  "idempotency_key": "sim-a-0001-decisao-02"
}
```

Uma prévia favorável não dispensa nova avaliação na confirmação. Responder com 403 para ação proibida, 404 para recurso invisível, 409 para revisão ou idempotência conflitante e 422 para requisito de negócio não cumprido. Ao usuário autorizado, mostrar uma correção concreta como “O parecer examina o TR v1. Solicite análise do TR v2”. Nunca revelar o título de peça restrita a quem não pode consultá-la.

## 8. Plano de implementação

As entregas são propostas para Charles e Claude Code. O agente implementa em PRs pequenos e fornece evidências. Charles decide as mudanças de arquitetura, valida os comportamentos de negócio e revisa as alterações críticas segundo a governança vigente. O primeiro passo pode ocorrer antes da disponibilidade do núcleo Rust.

| Entrega | Dependência | Trabalho | Critério de saída |
|---|---|---|---|
| E0 · Contrato | Visão atual | Propor ADR para modo controlado, empacotamento, limites e compatibilidade. Registrar escopo de EC04–EC08 | Charles aceita a separação entre roteiro, regra e autorização e o impacto nos marcos |
| E1 · Linguagem | E0 | Criar JSON Schema fechado, leitor restrito, catálogo de teste, diagnósticos e testes das três definições | T01–T03 passam e o pacote 14133 permanece válido |
| E2 · Avaliador Rust | E1 e workspace do M0 | Compilar grafo e regras, avaliar fatos, produzir plano e comparar percursos com os exemplos | T04 e T05 passam sem banco e sem efeitos externos |
| E3 · Execução transacional | E2, identidade, RLS, Cedar e auditoria do núcleo | Criar migrações, tarefas, histórico, recibos e comandos. Integrar segregação e A3 | T06–T09 passam em dois órgãos, inclusive com concorrência |
| E4 · Consulta jurídica | E3 e revisões documentais | Implementar chamadas, revisão de insumos, retorno idempotente e devolução | T10 e T11 demonstrados no M0-P |
| E5 · Caixa e prazos (M2) · Auditoria (depois do piloto) | E4 e calendário | Distribuir tarefas, apresentar impedimentos, prazos e acesso filtrado. **Depois do piloto:** ligar caso de auditoria independente | T13 no M2. T12 depois do piloto |
| E6 · Publicação controlada (M3) · Migração e desempenho (depois do piloto) | E5 e suporte a pacotes do M3 | Publicar, ativar e retirar versões (M3). **Depois do piloto:** comparar e migrar versões, testar desempenho | T15 e a parte de T14 sobre instalação e ativação no M3. A parte de migração de T14 e o T16 depois do piloto |

**Primeiro PR recomendado.** Adicionar apenas a proposta de ADR, o esquema experimental, as três definições e os testes de contrato. Preservar os roteiros v1. Antes de integrar persistência, revisar a compatibilidade com ADR 0008, ADR 0037 e os requisitos RF-TRB-07, RF-TRB-14 e RF-EXT-01 a 04. Se houver alteração em captura, auditoria ou destinação, atualizar a matriz arquivística conforme a governança do projeto.

### 8.1. Critérios de aceite da implementação

| ID | Experimento | Resultado obrigatório |
|---|---|---|
| T01 | Validar roteiro legado e tentar instalar definição controlada como roteiro v1 | Legado preservado. Formato incompatível recusado com diagnóstico |
| T02 | Inserir chave duplicada, alias, papel inexistente, tipo incorreto, campo estranho e referência quebrada | Rejeição na validação sem traceback ou armazenamento parcial |
| T03 | Remover retorno jurídico, criar recursão, estado isolado, ciclo sem saída e segregação impossível | Compilador identifica o erro e o caminho afetado |
| T04 | Fornecer zero, verdadeiro, número em texto, valor ausente e estimativa válida | Tipagem estrita. Ausência ou inconsistência bloqueia. R$ 288 mil com demais fatos válidos passa |
| T05 | Percorrer os seis caminhos da seção 10 duas vezes com as mesmas entradas | Mesmos destinos e planos ordenados, sem leitura externa pelo avaliador |
| T06 | Tentar decisão A3 por IA, MCP, extensão, worker e usuário sem alçada | Nenhuma decisão confirmada. Negativas registradas |
| T07 | Acumular papel de autor e revisor, trocar órgão e reutilizar conexão | Impedir revisão própria e leitura cruzada, inclusive em prévia e histórico |
| T08 | Disputar a mesma revisão com dois comandos e repetir pedido idêntico | Uma confirmação, um conflito e repetição sem tarefa duplicada |
| T09 | Interromper antes do commit e depois do commit antes da entrega da mensagem | Nenhum efeito parcial. Reprocessamento resulta em uma entrega lógica |
| T10 | Reconsultar após ajuste e entregar o parecer antigo novamente | Segunda espera permanece aberta até o retorno correto |
| T11 | Trocar o TR entre prévia e aprovação | Bloqueio com indicação da revisão superada. Histórico original preservado |
| T12 · *depois do piloto* | Abrir auditoria independente, contestar, tentar encerrar sem evidência e depois regularizar | Contratação não fica suspensa. Pendência impede encerramento até a verificação |
| T13 | Injetar feriado, vencer e reatribuir uma tarefa | Vencimento reproduzível e alerta único por ocorrência. Nenhuma decisão automática |
| T14 · *migração depois do piloto* | Publicar versão nova com casos antigos em andamento e tentar migrar com consulta aberta | Novos casos usam a ativação. Antigos conservam a versão. Migração indevida bloqueada |
| T15 | Recriar o histórico a partir das referências de uma decisão autorizada | Localizar definição, revisões, regra, fundamento, responsável e momento, respeitando as permissões atuais |
| T17 | Após parecer contrário, enviar `autorizar` sem `cites`, depois com `cites` da revisão superada do parecer (`parecer-01`) e por fim com a revisão vigente (`parecer-02`); escrever o nome do parecer só no texto da motivação | As duas primeiras tentativas e a citação só no texto são recusadas. Só a citação estrutural da revisão exigida em `requires` passa |
| T16 · *depois do piloto* | Medir 1.000 avaliações após aquecimento, definição de 100 estados e 32 comparações por regra | Meta de laboratório de p95 até 10 ms para avaliação pura. Relatar hardware, versão, amostra e latência transacional separadamente |

T16 é uma hipótese de desempenho. Registrar medições antes de adotar qualquer compromisso operacional. Os critérios T01–T16 precisam de evidências do produto integrado ou do componente indicado. O verificador de referência cobre somente parte dos casos.

## 9. Evoluções condicionadas à experiência do piloto

- **Ramos paralelos.** Abrir revisões técnica e orçamentária com identificadores de ramo e uma geração comum. Reunir apenas quando todos os ramos obrigatórios da geração atual tiverem concluído. Uma devolução invalida os resultados afetados. Nunca somar conclusões de gerações diferentes.
- **Espera por documento.** Vincular tipo, processo, revisão mínima e origem autorizada. A chegada do documento pode liberar uma tarefa de análise. Não implica aceite do conteúdo.
- **Tabelas de decisão.** Para alçadas ou classificação, propor entradas tipadas, intervalos explícitos e detecção de sobreposições e lacunas. A tabela sugere a instância competente. A autorização permanece no núcleo.
- **Modelador visual.** Gerar e ler a mesma representação tipada. Impedir que a interface publique um grafo que o compilador rejeite. Priorizar visualização somente leitura antes da edição.
- **Interação entre órgãos.** Exigir desenho específico para concessão de acesso, revogação, rastreio e minimização dos dados. Não estender a chamada interna de v0.1 a outro órgão por simples alteração do YAML.

## 10. Material reproduzível e limites da verificação

O material está em `docs/laboratorio/motor/`: `verificar.py`, `requirements.txt` e o diretório `exemplos/`. Executar em ambiente Python com a dependência instalada:

```bash
python -m pip install -r docs/laboratorio/motor/requirements.txt
python docs/laboratorio/motor/verificar.py
```

| Fluxo | Sequências verificadas no grafo |
|---|---|
| Contratação | enviar → ajustar → revisar → enviar → favoravel → autorizar. Outras execuções seguem enviar → contrario → negar e enviar → contrario → autorizar, ambas por `decidir_apos_contrario` com o parecer citado |
| Jurídico | submeter → recomendar. Outra execução segue submeter → refazer → submeter → aprovar |
| Auditoria | apontar → contestar → apontar → propor → complementar → propor → verificar → aprovar. Outra execução segue sem_achados |

O verificador lê os três exemplos, confere destinos, alcance, dependências, retornos e referências de regras. Percorre sete sequências de eventos, avalia sete combinações de fatos, confere quatro casos de citação estrutural (sem `cites`, revisão superada, citação só no texto e revisão vigente, parte do T17) e rejeita quatro alterações inválidas simuladas (destino, retornos, regra e motivação sem `reason`). Os percursos fornecem os retornos como entradas de teste. Não executam instâncias filhas reais.

O script não substitui o compilador de produção, não valida todo o esquema e não aplica autorização, segregação, acesso a documentos, calendários ou persistência. Usar somente com os exemplos controlados. O comando de instalação requer acesso ao pacote Python se a dependência não estiver disponível.

### Referências do projeto

- [Visão e arquitetura do Jequitibá, seções 5, 6, 8, 10, 11, 16 e 19](https://github.com/charlesmmorais/jequitiba/blob/bb80a05d36194d885a393e0e2658b01c107276f3/docs/visao-arquitetura.md).
- [Roteiro guiado de referência](https://github.com/charlesmmorais/jequitiba/blob/bb80a05d36194d885a393e0e2658b01c107276f3/pacotes/exemplos/br.gov.exemplo.contratacao-tic-14133/roteiros/contratacao-solucao-tic.yaml).
- `docs/laboratorio/M0-P.md`, cenário de laboratório para contratação de TIC, principalmente EC04 a EC08. O vínculo é de referência e não modifica a especificação anterior.
