# Jequitibá · M0-P — Contratação de TIC pela Lei 13.303/2016

**Especificação de produto e engenharia do laboratório · v0.2.1 · 19/12/2026 · Aprovada pelo revisor com a v0.9.6 (não normativa; aceite oficial só no produto)**

Local: `docs/laboratorio/M0-P.md`. Referência de arquitetura: proposta v0.9.6 (`docs/propostas/v0.9.6.md`) sobre a visão v0.9.7. Este documento define o que implementar e como demonstrar o resultado. Os testes especificados estão pendentes.

**Nomes usados neste documento.**

- **Fases de implementação: L1 a L7.** Na v0.1 eram F1 a F7; mudaram para não se confundirem com as fatias F01 a F12 do M0.
- **Etapas do cenário: EC01 a EC18.** Na v0.1 eram J01 a J18; mudaram para não se confundirem com as jornadas J1 a J8 do documento de visão.
- **Entregas do motor: E0 a E6** (`docs/laboratorio/motor-declarativo.md`).
- **Requisitos do laboratório: RP01 a RP16.** Na v0.2 eram P01 a P16; mudaram para não se confundirem com as pendências P-01 a P-34 de `docs/perguntas.md`.

**Mudanças da v0.2** (pedido do revisor, 19/12/2026):

- EC01–EC09 são implementadas de verdade; EC10–EC14 viram eventos externos com comprovante, sem lógica de certame; EC15–EC18 viram documentos e decisões, sem cálculo de medição, pagamento, saldo nem conciliação.
- O pacote estatal existente ganha versão nova, em vez de um pacote novo.
- A API do laboratório e o seletor de identidade ficam atrás de *feature* do Cargo.
- No fluxo de contratação, a decisão após parecer contrário exige motivação que cite o parecer.

## 1. Pergunta e decisão de produto

**Uma pessoa que assume um processo no meio da contratação consegue identificar a próxima providência, o responsável, o prazo e a evidência que sustenta a decisão sem reconstruir o histórico manualmente?**

A prova acompanha um serviço comum de TIC até o arquivamento. A demonstração central começa com uma devolução. O jurídico pede um critério objetivo de aceite. A equipe corrige o TR, o sistema identifica as peças afetadas e a autoridade vê exatamente o que mudou antes de decidir. Meses depois, o fiscal usa a mesma cláusula do TR para fundamentar a decisão sobre uma cobrança.

O marco termina quando a equipe demonstra essa continuidade com dados sintéticos, repete a execução a partir de uma base limpa e entrega as evidências da seção 10. Um resultado negativo de usabilidade orienta a revisão do produto. Nenhum resultado autoriza uso em produção.

### Limites da prova

| Implementar de verdade no laboratório | Representar só como evento externo registrado, com comprovante | Deixar para outros marcos |
|---|---|---|
| Dois órgãos isolados, papéis, tarefas, regras, documentos versionados, cálculo de preços da pesquisa (EC05), decisões, histórico e exportação. Etapas **EC01 a EC09**, do planejamento até a publicação | PCA, divulgação no portal e no DOU, **todo o certame (EC10 a EC14)**: disputa, negociação, habilitação, recursos, resultado e formalização. Também crédito, nota fiscal e pagamento | Identidade real, certificados, integração financeira, SEI, preservação permanente, IA generativa e operação em produção. **Cálculo de medição, pagamento, saldo e conciliação financeira** |
| Execução (EC15 a EC18) como **documentos e decisões**: a medição cita a cláusula do TR e o fiscal decide | Relógio controlado e calendário de teste | SRP, contratação direta, regimes especiais, aditivos completos, sanções e lógica de certame |

Cada tela e exportação deve exibir **SIMULAÇÃO · SEM EFEITO JURÍDICO**. Os adaptadores de laboratório só aceitam dados locais fictícios. Sem envio ao DOU, ao portal, a bancos ou a terceiros. Um evento externo registrado no processo não equivale à prática do ato real.

## 2. Base normativa e limites do perfil

A Lei 13.303 disciplina o regime da estatal. O perfil de referência usa o RILC público do Serpro, Deliberação LA-008/2024 (versão vigente conferida em 19/12/2026, V-55). Outra estatal precisa de perfil próprio. O protótipo não importa as regras do pacote de Lei 14.133 nem presume a aplicação geral da IN SGD/ME 94/2022. A classificação do objeto e o enquadramento cabem à autoridade competente.

| Origem | Aplicação ao cenário | Como comprovar no protótipo |
|---|---|---|
| Lei, arts. 28 a 32 e 40. RILC, arts. 18 e 26 | Contratação administrativa de serviço comum, com competição e pregão eletrônico escolhido | Registrar alternativas, justificativa de enquadramento e critérios objetivos. Interromper o roteiro se houver indicação de contratação direta ou tecnologia vinculada ao objeto social |
| RILC, arts. 19 a 25 | Formalizar, concluir ETP, pesquisar preços e especificar, nessa ordem | Registrar a cronologia de conclusão. Permitir rascunhos simultâneos motivados e preservar originais retificados |
| RILC, arts. 28 a 34 | Tratar minutas, análise jurídica e autorização conforme competência | Guardar versão da minuta, fundamento da rota, recomendações e decisões. Exigir motivação para recomendação não atendida e, após parecer contrário, motivação que cite o parecer |
| Lei, arts. 34, 39 e 51 a 62. RILC, arts. 36 a 43 | Orçamento restrito no caso escolhido, publicidade e sequência do certame | Duas visões dos autos e prazos de divulgação (EC09). O certame (EC10 a EC14) entra só como eventos externos com comprovante |
| Lei, arts. 68, 69, 71, 75 e 76. RILC, arts. 80 a 87 | Formalizar e divulgar o contrato, preservar vínculos e obrigações | Registrar a formalização como evento externo com comprovante e o contrato como documento vinculado aos autos |
| RILC, arts. 101 a 112 | Acompanhar execução, registrar ocorrências e relacionar fatura à prestação | Fiscal designado, documento de medição que cita a cláusula do TR, decisão do fiscal, fatura e comprovante como documentos |
| Decisões do M0-P | Mediana de três referências fictícias, dupla revisão, relógio virtual, estados e alertas abaixo | Regras identificadas como experimentais. Nenhuma vira obrigação legal geral |

**Pontos de validação institucional.** Antes de um piloto real, confirmar vigência e alterações do RILC, âmbito de aplicação frente ao RICTVOS, normas internas de preços e pagamentos, alçadas, delegações, modelos aprovados, rito do portal, contagem dos prazos, classificação e temporalidade. A falta de parâmetros reais permite somente simulação. O protótipo usa a rota integral e não concede dispensas de planejamento.

## 3. Dados reproduzíveis

**Processo SIM-A-0001.** A estatal fictícia A precisa de suporte remoto para 200 estações administrativas. O contrato anterior termina em 90 dias fictícios. A indisponibilidade do suporte compromete o atendimento interno. A estatal B recebe um processo de mesmo número local e com outro identificador global para testar isolamento.

| Dado | Valor usado na demonstração |
|---|---|
| Dimensionamento | 180 estações inventariadas e 20 novas já planejadas. Anexar inventário fictício e plano de expansão |
| Alternativas do ETP | Equipe própria sem capacidade disponível, atendimento avulso de custo variável, suporte mensal com cobertura definida. Justificar técnica e economicamente a opção mensal e a contratação em item único |
| Unidade de preço | Uma estação coberta durante um mês. 200 × 12 = 2.400 estações-mês |
| Expectativa inicial e previsão do ETP | R$ 125,00 por estação-mês, total de R$ 300.000,00. Preservar esta previsão após a pesquisa |
| Fontes sintéticas comparáveis | A, contrato recente a R$ 115,00. B, compra pública a R$ 120,00. C, cotação a R$ 130,00. Mesmo escopo, janela, impostos e unidade |
| Orçamento estimado restrito | Mediana de R$ 120,00 × 2.400 = R$ 288.000,00 (28.800.000 centavos). A escolha do método exige justificativa e revisão humana. **Único cálculo feito pelo sistema no cenário** |
| Certame (eventos externos) | Registrados com comprovante, sem cálculo nem classificação pelo sistema: ata da disputa (Alfa R$ 276.000,00; Beta R$ 282.000,00), registro da negociação (Alfa a R$ 264.000,00), habilitação, ausência de recurso, adjudicação e homologação |
| Contrato | Documento vinculado aos autos: R$ 110,00 por estação-mês, R$ 22.000,00 por mês, teto de R$ 264.000,00. A diferença frente à estimativa não é qualificada como economia realizada |
| Cláusula de nível de serviço do TR | 95% dos chamados elegíveis com primeira resposta em até quatro horas úteis. Na faixa de 90% a menos de 95%, redução de 5% do preço mensal. Abaixo de 90%, análise extraordinária. Período sem chamados exige decisão documentada |
| Medição do mês 3 | O fiscal registra o documento de medição com 94 de 100 chamados no prazo e **cita a cláusula do TR**. A contratada apresentou fatura de R$ 22.000,00. O fiscal **decide**, com motivação, devolver a fatura para correção a R$ 20.900,00. O valor é da decisão do fiscal, não de cálculo do sistema |
| Encerramento | Termo final com os documentos de medição, as decisões do fiscal e os comprovantes das 12 competências. O sistema confere a presença e o vínculo dos documentos; não soma nem concilia valores |

Não aplicar multa automaticamente. Se houver controvérsia, abrir ocorrência, registrar a manifestação da contratada e encaminhar à instância competente. Escopo constante de 200 estações em todas as competências.

### Papéis da demonstração

Charles pode alternar identidades fictícias em sessões separadas. O seletor de identidade existe **só em build com a feature de laboratório do Cargo** (seção 6.3) e registra cada troca. Uma pessoa operando o teste não comprova segregação institucional.

| Papel | Pode praticar | Não pode praticar neste perfil |
|---|---|---|
| Demandante | Justificar, quantificar e detalhar a necessidade | Autorizar a própria demanda |
| Planejamento e área técnica | Elaborar ETP, riscos, preços, TR e respostas | Autorizar as próprias peças |
| Consultoria jurídica | Registrar manifestação e recomendações | Homologar ou editar o TR do autor |
| Autoridade competente | Decidir dentro da alçada simulada, devolver e motivar | Decidir fora da vigência da delegação |
| Compras e agente da licitação | Instruir edital e registrar eventos externos do certame com comprovante | Alterar comprovante já incorporado |
| Gestor e fiscal | Gerir obrigações, registrar medição com citação da cláusula e decidir sobre a fatura | Autorizar o próprio pagamento |
| Financeiro | Registrar o comprovante de pagamento simulado como documento | Substituir a decisão do fiscal |
| Auditor | Consultar autos conforme escopo e exportar evidência autorizada | Alterar documentos ou praticar decisões |

## 4. Jornada ponta a ponta

Cada etapa concluída registra ator, papel, órgão, instante, fundamento, versão das entradas, resultado e tarefa seguinte. Toda tarefa ativa tem titular nominal, unidade e prazo. Esperas externas também têm titular encarregado de cobrar o retorno.

| Etapa | Quem age e o que faz | Saída necessária para avançar |
|---|---|---|
| EC01 · Demanda | Demandante registra objetivo estratégico, necessidade, motivação, resultados, impactos da não contratação e expectativa de valor | Documento de formalização versionado e enviado à autoridade |
| EC02 · Priorização | Autoridade autoriza a demanda. Demandante registra priorização no PCA simulado e complementa quantitativos | Referência do PCA, decisão e responsável pelo planejamento. Sem prioridade, manter em espera |
| EC03 · Autuação | Planejamento promove a demanda uma única vez, registra classe, acesso, interessados, equipe e rito | Processo com identificador SIM, cronograma, pacote fixado e verificação de conflitos |
| EC04 · ETP | Equipe compara alternativas, fundamenta dimensão, valor previsto, riscos e viabilidade | ETP e matriz. Inviabilidade leva à decisão de reformular ou encerrar motivadamente |
| EC05 · Pesquisa | Analista vincula fontes, datas, condições e evidências, normaliza unidades, justifica exclusões e método | Memória reproduzível, preço estimado e revisão. Incomparabilidade impede conclusão |
| EC06 · Especificação | Equipe elabora TR ou PB, critérios de seleção, medição, pagamento, riscos e gestão | TR no caso-base, anexos e minuta coerentes com o ETP e a pesquisa |
| EC07 · Jurídico | Planejamento indica a alteração da minuta-padrão sobre medição e pede análise específica. Jurídico solicita fórmula objetiva | Parecer, resposta por recomendação e versões corrigidas. Na rota sem novo exame, registrar minuta, versão e hipótese aplicável |
| EC08 · Autorização | Autoridade verifica alçada, instrução, disponibilidade prevista e recomendações. Analisa proposta de decisão. **Após parecer contrário, a decisão exige motivação que cite o parecer** | Decisão de contratar vinculada às versões finais, distinta da autorização de EC02 |
| EC09 · Publicidade | Compras consolida edital e minuta, gera cópia pública e registra a divulgação no portal, internet e DOU como evento externo com comprovante | Comprovantes simulados, data de sessão, prazo mínimo de divulgação contado no calendário, esclarecimentos e impugnações decididos antes da continuidade |
| EC10 · Disputa | **Evento externo.** Agente registra a ata da disputa com comprovante | Ata anexada. O sistema não classifica nem calcula |
| EC11 · Negociação e habilitação | **Evento externo.** Agente registra o resultado da negociação e a decisão de habilitação, com comprovante | Registro anexado. Se o comprovante indicar inabilitação, a continuidade depende de novo evento registrado |
| EC12 · Recursos | **Evento externo.** Compras registra o encerramento da fase recursal ou a decisão do recurso, com comprovante | Registro anexado. O sistema não infere prazos recursais |
| EC13 · Resultado | **Evento externo.** Registrar adjudicação e homologação, ou anulação ou revogação, com comprovante | Resultado registrado. Resultado negativo devolve a planejamento para decisão humana |
| EC14 · Formalização | **Evento externo.** Compras registra o contrato assinado e os extratos, com comprovante. O contrato vira documento dos autos | Contrato vinculado, vigência, designação de gestor, fiscal e preposto. Sem fiscal designado, EC15 não começa |
| EC15 · Execução | Gestor registra reunião inicial, ordem de início e calendário. Fiscal registra entregas, chamados e ocorrências | Doze competências abertas uma vez. Cada competência só avança com o documento de medição |
| EC16 · Medição | Fiscal registra o **documento de medição, citando a cláusula do TR**, ouve a contratada quando houver divergência e **decide** sobre a fatura, com motivação | Medição com cláusula citada e decisão do fiscal. Medição sem cláusula citada não é aceita. Fatura devolvida volta como nova versão |
| EC17 · Pagamento | Financeiro registra o comprovante de pagamento simulado como documento, vinculado à decisão do fiscal | Um comprovante por competência, vinculado. Repetir EC15 a EC17 até a última competência |
| EC18 · Encerramento | Gestor confere obrigações, ocorrências, garantias se houver e transição do serviço. Responsável arquivístico registra destinação prevista | Termo final, índice de peças, conferência de presença dos 12 documentos de medição, decisões e comprovantes, classificação e arquivamento simulado. Sem eliminação de documentos |

### 4.1. Exceções que mudam o fluxo

| Evento | Comportamento esperado |
|---|---|
| Retificação antes da publicação | Preservar versão anterior e motivo. Marcar como pendentes as validações dependentes. Reapresentar diferenças e obter nova decisão quando a base da autorização mudar |
| Mudança após publicação | Suspender avanço. Registrar análise de impacto. Se afetar propostas, registrar nova divulgação e reabrir o prazo de divulgação. Sem impacto, exigir justificativa expressa conforme art. 39, parágrafo único |
| Parecer contrário | A autoridade só decide com motivação que cite o parecer. Sem essa citação, a decisão é recusada |
| Resultado negativo do certame (deserta, fracassada, revogação) | Registrado como evento externo. Devolver a planejamento para decisão humana. Nenhuma conversão automática em dispensa |
| Evento externo repetido com conteúdo diferente | Abrir conflito para revisão. Não substituir o registro anterior |
| Alteração de quantidade, prorrogação ou sanção | Abrir expediente vinculado para análise humana. Manter a versão vigente até decisão formal. Não implementar cálculo automático de direito a aditivo |
| Última medição com pendência | Manter o processo em encerramento até a decisão do fiscal sobre a pendência e atribuir responsável por eventual obrigação residual |

### 4.2. Prazos e informações restritas

Para o serviço de menor preço do exemplo, configurar intervalo mínimo de 15 dias úteis para propostas conforme art. 39, II, a, contado em EC09. Os prazos do certame (EC10 a EC14) não são calculados: valem as datas dos comprovantes registrados.

O calendário fictício usa segunda a sexta, fuso America/Sao_Paulo, feriados injetáveis, exclusão do dia inicial e inclusão do vencimento. É uma convenção de teste. Registrar a regra e a data inicial que produziram cada vencimento. Suspensão, alteração da data-base e retomada exigem motivo. Um alerta vencido jamais pratica um ato em nome da autoridade.

No caso-base, o orçamento permanece restrito durante a disputa. A projeção pública admite quantitativos e informações necessárias à proposta, exclui preços de referência, anexos de pesquisa, previsões que revelem a estimativa e campos derivados. Disponibilizar o acesso de controle previsto em lei com registro de consulta. Eventual divulgação posterior requer evento próprio, base e competência. Não estender essa regra indistintamente a outros critérios de julgamento.

## 5. Requisitos verificáveis

Os identificadores locais complementam a arquitetura. RF-TRB-01 a 07, RF-DOC-01 e 03, RF-EXT-01, 03 e 04 e RF-ARQ-12 têm cobertura parcial. O M0-P não encerra nenhum requisito completo do M0 a M4.

| ID | Requisito funcional | Etapas | Aceite |
|---|---|---|---|
| RP01 | Instalar e validar a nova versão do pacote estatal, exibir prévia, rejeitar regime incompatível e fixar versão por processo | EC01–EC03 | AC01 |
| RP02 | Diferenciar demanda, priorização, processo e autorização de contratar. Preservar vínculo e impedir duplicação | EC01–EC08 | AC02 |
| RP03 | Exibir na caixa a próxima tarefa, responsável, prazo, pendência e documento de origem | EC01–EC18 | AC03 |
| RP04 | Gerar ETP, matriz e TR com campos rastreáveis. Bloquear omissões obrigatórias e tratar inviabilidade | EC04–EC06 | AC04 |
| RP05 | Normalizar preços, recalcular totais e preservar referência aceita ou rejeitada com motivo | EC05–EC06 | AC05 |
| RP06 | Comparar versões, responder a recomendações, exigir citação do parecer contrário e reabrir decisões afetadas por mudança | EC07–EC09 | AC06 |
| RP07 | Conferir órgão, competência, origem humana e segregação em cada decisão | EC02–EC18 | AC07 |
| RP08 | Projetar autos públicos por campos permitidos e controlar acesso à pesquisa, inclusive exportações | EC05–EC18 | AC08 |
| RP09 | Controlar divulgação, prazo mínimo de divulgação e retificações no calendário do processo | EC09 | AC09 |
| RP10 | Registrar os eventos externos do certame com comprovante, origem e identificador únicos, e abrir conflito para evento repetido divergente, sem lógica de certame | EC10–EC14 | AC10 |
| RP11 | Vincular o contrato registrado aos autos e exigir a designação do fiscal antes da execução | EC14–EC15 | AC11 |
| RP12 | Exigir, em cada competência, documento de medição que cite a cláusula do TR e decisão motivada do fiscal sobre a fatura. Sem cálculo de desempenho nem de preço | EC15–EC16 | AC12 |
| RP13 | Encerrar só com os documentos de medição, decisões do fiscal e comprovantes das 12 competências presentes e vinculados, sem duplicidade. Sem cálculo de pagamento, saldo nem conciliação | EC17–EC18 | AC13 |
| RP14 | Reconstituir a história com documentos anteriores, decisões, acessos e eventos externos | EC01–EC18 | AC14 |
| RP15 | Retomar após falha e rejeitar comando concorrente obsoleto sem gravar avanço parcial | EC01–EC18 | AC15 |
| RP16 | Medir a jornada e testar a compreensão das pendências por outro perfil | EC07, EC16 | AC16 |

### Conteúdo mínimo das peças

- **ETP e matriz.** Necessidade, quantitativos, alternativas, justificativa técnica e econômica, previsão de valor, riscos e conclusão de viabilidade. Cada risco tem causa, evento, consequência, probabilidade, impacto, prevenção, contingência e responsável. Distinguir riscos do planejamento da alocação contratual entre as partes.
- **Exemplo de risco.** Inventário atrasado reduz a cobertura efetiva. A área técnica confere a base antes do início e o fiscal reconcilia os ativos mensalmente. Divergência abre ocorrência com prazo e evidência.
- **Pesquisa.** Fonte, data, documento, escopo, unidade original, unidade normalizada, quantidade, custos incluídos, tratamento, motivo e revisor. Registrar método, conjunto aceito e resultado sem substituir a previsão do ETP.
- **TR ou PB.** Objeto e especificações, níveis de serviço e sanções, preços e pagamento, necessidade, seleção, aceitabilidade de preços, gestão e riscos. Definir chamados elegíveis, janela de atendimento, pausas, fonte dos horários, arredondamento e contestação, **em cláusulas identificadas que a medição possa citar**. Separar anexo restrito.
- **Parecer e decisão.** Referências das peças examinadas, pedido, recomendação, resposta, motivação e evidência. Mostrar à autoridade as pendências e o impacto da alteração em vez de oferecer aprovação genérica. Após parecer contrário, a motivação cita o parecer.
- **Contrato.** Documento vinculado aos autos, registrado com o comprovante da formalização. Conferir a presença de objeto, preço, prazos, responsabilidades e vinculação ao edital e à oferta, sem cálculo.
- **Medição e encerramento.** Competência, cláusula do TR citada, chamados informados pelo fiscal, manifestação da contratada, decisão motivada do fiscal, fatura, comprovante, ocorrências, transição e termo final.

## 6. Arquitetura de implementação

Usar o monólito modular Rust/Axum, a aplicação web Vite e PostgreSQL 18 previstos no projeto. Reutilizar a fundação do M0 à medida que estiver disponível. Começar com o pacote, o validador e testes de domínio puros. A demonstração integrada depende de isolamento e autorização reais no laboratório. Não criar infraestrutura paralela permanente.

```mermaid
flowchart TD
    UI["Caixa, processo e revisão"] --> API["Axum · comandos e consultas"]
    API --> AUTH["Identidade de teste e políticas Cedar"]
    AUTH --> APP["Serviço de aplicação"]
    APP --> WORK["Processos e tarefas"]
    APP --> DOC["Documentos e decisões"]
    APP --> TIC["Regras da contratação (preços da pesquisa)"]
    APP --> SIM["Adaptadores locais"]
    WORK --> TX["Transação PostgreSQL com RLS"]
    DOC --> TX
    TIC --> TX
    TX --> AUD["Histórico e eventos confirmados"]
    SIM --> EXT["Eventos externos e relógio simulados"]
```

### 6.1. Fronteiras

O núcleo conhece processos, tarefas, documentos, prazos e autorizações. O pacote declara conteúdo e referências. Um módulo de aplicação de TIC calcula **só os preços da pesquisa** (EC05), valida o roteiro e relaciona competências ao contrato. **Não há módulo de cálculo de medição, pagamento, saldo ou conciliação financeira**: medição e encerramento são documentos e decisões. Não incluir código executável no pacote. O pacote não concede permissões e não altera políticas de acesso.

Os adaptadores de teste registram eventos externos com comprovante e consultam o calendário. Validar origem, órgão, identificador externo único, sequência e referência ao processo. Evento repetido com conteúdo diferente abre conflito para revisão. A aplicação não emite comprovantes reais.

### 6.2. Modelo lógico mínimo

| Entidade | Campos essenciais e invariantes |
|---|---|
| Demand / Case | tenant_id, id, número local, demand_id, tipo, classe, acesso, pacote e versão, fase, titular, revisão. Uma promoção por demanda e órgão |
| Task | processo, etapa, titular, unidade, prazo, calendário, motivo de espera e estado. Encerrar ou substituir a tarefa na mesma transação da transição |
| Document / Revision | tipo, autor, versão, conteúdo, referência ao original, motivo, acesso e dependências. Revisão concluída nunca é sobrescrita. Medição, fatura, comprovante e contrato são documentos |
| Decision | ato, identidade, papel, origem, delegação, fundamento, resultado, conjunto exato de revisões e documentos citados na motivação. Nova decisão referencia a anterior |
| PriceSample / Estimate | fonte, unidade, preço em centavos, fator de conversão, inclusão, justificativa, método e versão da memória |
| ExternalEvent | etapa (EC09 a EC14), origem, identificador externo único, tipo, data do comprovante, comprovante anexado e conflito, se houver |
| Contract | documento do contrato, vigência, gestor, fiscal e preposto designados |
| AuditEvent / AccessLog | evento, ator, origem, órgão, instante, ação, recurso, revisão e correlação. Separar alterações de tentativas e leituras |

Todas as tabelas de negócio incluem tenant_id. Chaves estrangeiras compostas impedem vínculos entre órgãos. Aplicar RLS com contexto transacional definido pelo servidor a partir da sessão validada e papel de aplicação sem BYPASSRLS. Conexão reutilizada não pode herdar identidade. Falta de contexto deve negar acesso. Usar o mecanismo de auditoria do M0 quando disponível. Até lá, registrar eventos transacionais locais identificados como provisórios, sem alegar garantias de preservação.

### 6.3. Transações e interface

Operações sob `/api/lab/v1`. **Ficam atrás de uma feature do Cargo (proposta: `laboratorio`), junto com o seletor de identidade.** O código só é compilado quando a feature está ligada. Nenhum build de produção liga essa feature, e a esteira tem um teste que falha se o binário de produção expuser `/api/lab/v1` ou o seletor. **Desligar por configuração não basta.**

| Operação | Entrada principal | Resultado |
|---|---|---|
| POST /demands | pacote, necessidade e dados iniciais | Demanda e tarefa de autorização |
| POST /demands/{id}/promote | revisão esperada e referência PCA | Processo único e vínculo |
| POST /cases/{id}/documents/{doc}/revisions | versão-base, campos e motivo | Revisão, diferenças e dependências afetadas |
| POST /cases/{id}/decisions | ato, resultado, fundamento, revisões examinadas e documentos citados | Decisão, próxima tarefa e nova revisão |
| POST /cases/{id}/external-events | etapa, origem, identificador, tipo e comprovante | Evento registrado ou conflito |
| GET /cases/{id} e GET /cases/{id}/export | projeção solicitada | Conteúdo limitado ao acesso efetivo, índice e histórico permitido |

Medição, fatura e comprovante de pagamento entram pela rota de documentos, e a decisão do fiscal pela rota de decisões. Não há rota de cálculo de medição nem de pagamento.

Cada mutação exige chave de idempotência e, para recurso existente, revisão esperada. Autorizar antes de devolver resposta armazenada. Repetição idêntica no mesmo escopo devolve o resultado original. Mesma chave com outro corpo ou revisão concorrente gera 409. Campos inválidos geram 422 com indicação de correção. Ato vedado gera 403 e recurso fora do órgão retorna 404 sem confirmar sua existência.

Na transação, carregar estado, validar política e pré-condições, persistir alterações, fechar tarefa anterior, abrir próxima, registrar evento e confirmar em conjunto. Em caso de falha, desfazer o conjunto. Registrar negativas em trilha separada que sobreviva à reversão (`access_log`, ADR 0043). Valores monetários em centavos e nunca em ponto flutuante binário.

### 6.4. Telas da prova

1. **Minha caixa** mostra ação, órgão, prazo, atraso e motivo de espera. Um clique abre a pendência.
2. **Processo** reúne fase, linha do tempo, peças, decisões, eventos externos e titular. A informação restrita é filtrada no servidor.
3. **Revisão** apresenta diferenças entre versões, recomendação e resposta lado a lado. A decisão identifica a versão examinada e os documentos citados.
4. **Execução** mostra as 12 competências com o documento de medição, a cláusula citada, a decisão do fiscal, a fatura e o comprovante de cada uma. Não mostra valores calculados pelo sistema.

## 7. Pacote declarativo

**Evoluir o pacote existente** `pacotes/exemplos/br.gov.exemplo.contratacao-tic-estatal-13303/` para uma **nova versão**, em vez de criar um pacote.

**Regra de versão (decisão do revisor, 19/12/2026):**

- **1.1.0** enquanto o pacote continuar no manifesto `jequitiba.pacote/v1` (roteiro guiado);
- **2.0.0** quando passar ao manifesto `jequitiba.pacote/v2`, com `contents.process_definitions` (ADR 0048).

A mudança de formato do manifesto é incompatível para leitores v1, por isso muda a versão maior. Não criar pacote novo. A cópia da versão 1.0.0 fica preservada para regressão. O pacote `br.gov.exemplo.contratacao-tic-14133` continua **intacto** como controle de regressão. Validar os campos contra o esquema do repositório antes de introduzir qualquer extensão.

| Caminho relativo no pacote estatal | Mudança na nova versão |
|---|---|
| pacote.yaml e LEIA-ME.md | Versão 1.1.0 (manifesto v1) ou 2.0.0 (manifesto v2), conforme a regra acima; inventário, limitações e aviso de simulação |
| tipos/ e campos/ | Campos para EC01–EC09, eventos externos EC10–EC14 e documentos EC15–EC18 |
| roteiros/ | Roteiro guiado com EC01 a EC18, separando a autorização da demanda (EC02), a aprovação do planejamento e a autorização de contratar (EC08), com identificadores e evidências distintos |
| modelos/ | Modelos existentes reaproveitados (DOD, ETP, matriz de riscos, orçamento estimado, TR) e novos: resposta jurídica, decisão, registro de evento externo, documento de medição com campo de cláusula citada, decisão do fiscal e termo de encerramento |
| checklists/ | Seções exigidas, referência a campos e evidência por regra, inclusive a citação da cláusula na medição |
| textos/ | Aviso de simulação, orientações de preenchimento e mensagens de devolução |

**Primeiro, corrigir o validador** (fase L1): se o manifesto falhar no esquema, a análise semântica para. O manifesto mínimo inválido `apiVersion: errado` deve retornar reprovação legível, caminho do erro e saída diferente de zero, sem traceback. Testar também referência ausente, variável desconhecida, seção inexistente e código em pacote de conteúdo. A correção fica em `sdk/esquema/`, caminho crítico: o merge é do revisor.

## 8. Plano de implementação para Charles e Claude Code

Usar uma entrega revisável por vez. Claude Code implementa e testa. Charles decide mudanças de escopo, resolve dúvidas de regra e revisa alterações críticas conforme a governança vigente no repositório (ADR 0041, adendo 2, já incorporado). Não alterar a governança para executar o marco.

| Fase | Depende de | Implementação e demonstração de saída |
|---|---|---|
| L1 · Pacote | Repositório atual; pode começar logo após a aprovação da v0.9.6 | Corrigir o diagnóstico do validador, evoluir o pacote estatal para a nova versão e criar exemplos válidos e inválidos. Demonstrar AC01 e manter 14133 aprovado |
| L2 · Domínio | L1 e workspace Rust do M0 para integração | Implementar tipos, transições, calendário e preços da pesquisa com testes puros. Mostrar cálculo da estimativa, devolução e retorno sem depender de interface |
| L3 · Fundação de teste | L2 e contexto de órgão, RLS e políticas do M0 | Criar migrações, dois órgãos, sessões, decisões, tarefas, histórico e negativas. Exigir AC07, AC08 e AC15 antes da demonstração integrada |
| L4 · Planejamento | L3 | Entregar caixa, EC01 a EC09, documentos e revisão. Demonstrar estimativa, TR devolvido, autorização sobre a versão corrigida e publicação |
| L5 · Seleção | L4 | Entregar o registro dos eventos externos EC10 a EC14 com comprovante e a projeção pública. Reproduzir evento repetido divergente e resultado negativo devolvido a planejamento |
| L6 · Execução | L5 | Entregar EC15 a EC18 como documentos e decisões. Percorrer 12 competências com a decisão do fiscal no mês 3, verificar encerramento e exportação |
| L7 · Avaliação | L6 | Recriar laboratório vazio, rodar todos os testes, demonstrar a jornada, registrar tempos, limitações e decisão de continuidade |

**Primeira entrega útil.** Executar L1 sem aguardar toda a infraestrutura. A entrega inclui modelos preenchidos com dados sintéticos e testes negativos. Não declarar o marco concluído com base apenas na validação do pacote.

Comandos de validação a partir da raiz do repositório, com PyYAML e jsonschema no ambiente de desenvolvimento:

```bash
set -eu
for pacote in contratacao-tic-14133 contratacao-tic-estatal-13303
do
  python3 sdk/esquema/validar_pacote.py \
    "pacotes/exemplos/br.gov.exemplo.${pacote}" \
    sdk/esquema/pacote.schema.json
done
```

Criar em L7 os alvos propostos `make m0p-seed`, `make m0p-test` e `make m0p-demo`. Restringir a carga ao banco efêmero identificado para M0-P. Recusar outro destino. O primeiro alvo cria dados isolados, o segundo executa testes reproduzíveis e o terceiro inicia a demonstração. Os três só funcionam em build com a feature de laboratório. Integrar os testes rápidos à esteira do M0 quando disponível.

## 9. Critérios de aceite

Toda execução começa com versão de código, versão do pacote, perfil normativo, calendário e conjunto de dados registrados. Testes negativos devem conferir o motivo da rejeição e a ausência de mudança indevida. Uma exceção não tratada reprova o teste mesmo que a operação tenha sido interrompida.

| ID | Ação de teste | Resultado obrigatório |
|---|---|---|
| AC01 | Validar os dois pacotes, tentar instalar 14133 no perfil de estatal e testar manifesto inválido | Ambos os pacotes corretos passam no esquema. Perfil recusa 14133. Inválido retorna diagnóstico sem traceback. A nova versão do pacote estatal não altera autos anteriores |
| AC02 | Promover sem prioridade, depois promover duas vezes com o PCA e tentar publicar usando apenas EC02 | Primeira tentativa bloqueada, um único processo criado, publicação bloqueada sem EC08 |
| AC03 | Devolver TR com prazo e transferir titular | Caixa do novo titular mostra motivo, peça e prazo. Histórico identifica titular anterior. Nenhuma tarefa ativa sem dono |
| AC04 | Remover memória de quantidade, concluir ETP inviável e tentar concluir pesquisa antes do ETP | Indicar campo faltante, oferecer apenas reformulação ou encerramento para inviabilidade e bloquear conclusão fora de ordem |
| AC05 | Incluir quarta fonte anual sem fator de conversão, depois excluí-la com motivo | Bloquear comparação indevida. Recalcular R$ 288.000,00 com as três referências e manter R$ 300.000,00 no ETP |
| AC06 | Alterar fórmula do TR autorizado, recusar recomendação sem justificar e decidir após parecer contrário sem citar o parecer | Preservar v1, invalidar aceite dependente, exigir motivo e nova decisão sobre v2. Recusar a decisão sem citação do parecer contrário. Exibir diferenças antes da autorização |
| AC07 | Tentar autoaprovação, delegação vencida, decisão via IA, MCP ou extensão e consulta de A a B na mesma conexão reutilizada | Negar todas as tentativas, sem mutação de negócio. Registrar negativas e permitir decisão humana válida de outra identidade |
| AC08 | Consultar estimativa por tela, API, índice, histórico, anexo e exportação usando perfil público e controle autorizado | Nenhum preço restrito ou derivado na projeção pública. Controle acessa a memória e produz registro de leitura |
| AC09 | Usar 14 e 15 dias úteis de divulgação, inserir feriado e retificar escopo após a publicação | Rejeitar 14, admitir 15 quando cumpridos os demais requisitos, recalcular com o feriado e exigir nova divulgação após a retificação |
| AC10 | Registrar os eventos EC10 a EC14 com comprovante, repetir um evento com conteúdo diferente e registrar um resultado negativo em cenário separado | Eventos registrados com origem e identificador únicos. O evento divergente abre conflito sem substituir o anterior. O resultado negativo devolve a planejamento para decisão humana, sem contrato |
| AC11 | Tentar iniciar a execução sem o contrato registrado e depois sem fiscal designado | Bloquear separadamente. Com o contrato registrado e o fiscal designado, abrir exatamente 12 competências |
| AC12 | Registrar a medição do mês 3 sem citar a cláusula do TR; depois, com a citação, registrar a decisão do fiscal de devolver a fatura de R$ 22.000,00 para R$ 20.900,00 | A medição sem cláusula é recusada. Com a cláusula, a decisão motivada do fiscal é registrada e a fatura corrigida entra como nova versão. O sistema não calcula o valor |
| AC13 | Registrar um comprovante duas vezes para a mesma competência, tentar encerrar com uma competência sem documento e depois encerrar completo | Nenhuma duplicidade, bloqueio do encerramento incompleto e fechamento com os 12 documentos de medição, decisões e comprovantes vinculados. Sem conciliação de valores |
| AC14 | Exportar histórico autorizado e reconstruir o caminho da cláusula do TR até a fatura corrigida | Identificar TR, cláusula, medição, decisão do fiscal, faturas e comprovante, com versões anteriores e registros de acesso |
| AC15 | Enviar duas decisões simultâneas sobre a mesma revisão e interromper uma transação antes da confirmação | Uma decisão válida, outra em conflito. Após reinício, nenhuma tarefa órfã ou registro parcial. Repetição idempotente preserva o resultado |
| AC16 | Entregar EC07 e EC16 a um perfil que não estava na tela anterior e cronometrar a identificação da pendência | Nos dois casos, indicar corretamente ação, titular, prazo e evidência em até 60 segundos por caso, sem consultar histórico fora do sistema |
| AC17 | Construir o binário de produção e procurar a API do laboratório e o seletor de identidade | Build sem a feature de laboratório não expõe `/api/lab/v1` nem o seletor. O teste falha se algum dos dois aparecer |

### Como medir sem confundir demonstração e validação

AC01 a AC15 e AC17 são verificações funcionais e técnicas. AC16 é uma meta experimental de compreensão. Com Charles alternando papéis, registrar AC16 como ensaio interno e informar o possível efeito de memória. Para validação com usuários, repetir com participantes que desconheçam o caso e registrar acertos, erros, tempo individual e necessidade de ajuda. Sem comparação equivalente no processo atual, não declarar ganho de produtividade ou superioridade em relação ao SEI.

Registrar também tempo de preenchimento de EC01 a EC08, quantidade de campos redigitados, devoluções por omissão e tentativas de decisão sobre versão superada. Separar tempo ativo de esperas simuladas. O ensaio não substitui a meta de usabilidade do piloto M10.

## 10. Roteiro de demonstração e decisão de saída

1. Carregar A e B e instalar a nova versão do pacote estatal em A. Abrir a demanda, apresentar a expectativa de R$ 300 mil e demonstrar as duas autorizações em momentos distintos.
2. Gerar ETP, matriz e memória de R$ 288 mil. Mostrar o que uma pessoa sem acesso à pesquisa consegue visualizar.
3. Devolver a primeira versão do TR pela ausência da fórmula. Corrigir, apresentar diferenças e autorizar a contratação. A tentativa de decisão automatizada deve falhar. Publicar (EC09).
4. Registrar os eventos externos do certame e a formalização com comprovantes. Mostrar o contrato vinculado e a cláusula de desempenho do TR.
5. Avançar o relógio até o mês 3. Registrar a medição citando a cláusula, a decisão do fiscal sobre a cobrança de R$ 22.000,00 e a fatura corrigida de R$ 20.900,00. Completar os demais períodos com documentos sintéticos e decisões humanas de teste. Não criar decisões automáticas.
6. Encerrar com os 12 conjuntos de documentos, arquivar e exportar o índice. Reconstruir a decisão com base na versão efetivamente contratada. Reabrir a sessão em B e comprovar isolamento.

**Evidências de saída propostas** em `evidencias/M0-P/<execucao>/`, exclusivamente com dados de teste.

| Arquivo | Conteúdo mínimo |
|---|---|
| execucao.json | Commit, perfil, versão do pacote, data, calendário e identificador da carga |
| aceite.csv | ID, resultado, esperado, observado, evidência e responsável pela conferência |
| historico.json | Atores fictícios, versões, transições, correlações e eventos de acesso autorizados |
| competencias.csv | Doze competências com o documento de medição, a cláusula citada, a decisão do fiscal e o comprovante. Sem valores calculados pelo sistema |
| avaliacao.md | Tempos, erros, limitações, decisões pendentes e recomendação de continuidade |

**Decisão de Charles.** Avançar para integração dos componentes reutilizáveis se AC01 a AC15 e AC17 passarem em duas execuções limpas, AC16 atingir a meta no ensaio e os artefatos permitirem reconstruir o caso. Se apenas AC16 falhar, revisar a interface e repetir o ensaio. Falha de isolamento, autorização ou integridade bloqueia o aceite técnico. Marcar itens não executados como pendentes.

## 11. Referências e manutenção

- [Lei 13.303/2016 — texto do Planalto](https://planalto.gov.br/ccivil_03/_ato2015-2018/2016/lei/l13303.htm). Conferir especialmente arts. 28 a 34, 39, 40, 51 a 62 e 68 a 76.
- [Regulamento de Licitações e Contratos do Serpro — Deliberação LA-008/2024](https://www.transparencia.serpro.gov.br/acesso-a-informacao/licitacoes-e-contratos/documentos/regulamento). Referência do perfil experimental, especialmente arts. 13, 18 a 26, 28 a 43, 80 a 87 e 101 a 112.
- [Documentos de licitações e contratos do Serpro](https://www.transparencia.serpro.gov.br/acesso-a-informacao/licitacoes-e-contratos/documentos). Conferir os regulamentos disponíveis e o enquadramento antes de atualizar o perfil.
- Documento de visão (`docs/visao-arquitetura.md`), proposta v0.9.6 (`docs/propostas/v0.9.6.md`), plano do motor (`docs/laboratorio/motor-declarativo.md`) e plano do M0 (`docs/marcos/M0.md`).
- Pacotes de referência em `pacotes/exemplos/` e validador em `sdk/esquema/validar_pacote.py`. Reutilizar convenções de formato, mantendo separadas as regras de cada regime.

A cada mudança normativa, registrar fonte, vigência, responsável pela análise e casos afetados. Publicar nova versão do perfil e testar regressões. Processos em curso conservam a versão anterior até decisão fundamentada de transição.
