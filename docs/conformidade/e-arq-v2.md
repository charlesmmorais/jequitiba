# Apêndice B — Conformidade do Jequitibá com o e-ARQ Brasil v2

Versão 0.3 · 19/12/2026 · Acompanha a versão 0.9.7 do Documento de Visão e Arquitetura

**Status: normativo** para a conformidade arquivística desde a v0.9.3 (P-22), subordinado ao Documento de Visão e Arquitetura. Em caso de divergência, vale o documento principal; o agente registra a divergência em `docs/perguntas.md`.

Versão 0.1 (base v0.9.2): análise inicial. Versão 0.2: números de ADR e de pendência ajustados à v0.9.3, requisitos novos incorporados ao documento principal e correções na matriz (ver "Histórico" no fim).

## Fonte

- e-ARQ Brasil, versão 2 (Resolução Conarq nº 50/2022), PDF oficial, 225 páginas (V-34):
  https://www.gov.br/arquivonacional/pt-br/servicos/publicacoes/e-arq-brasil_v2.pdf
  (o link anterior, `gov.br/conarq/.../EARQV203MAI2022.pdf`, abre uma página do portal, não o arquivo)
- A matriz `e-arq-v2-matriz.csv` traz os **391 requisitos** da Parte II extraídos do PDF, com o texto oficial e a obrigatoriedade: 239 obrigatórios (O), 134 altamente desejáveis (AD) e 18 facultativos (F).
- O esquema de metadados (Parte II, Metadados) ainda não foi mapeado elemento a elemento. Isso é tarefa do M5 (ver "Modelo de metadados").

## Como ler a coluna "Situação"

| Situação | Significado |
| --- | --- |
| Atendido | O documento de arquitetura já define a função, com requisito (RF/RNF), seção ou ADR indicados em "Onde". |
| Previsto, a detalhar | A função existe no documento, mas no nível de um RF geral. O marco indicado DEVE detalhá-la no plano de marco conforme o texto do e-ARQ. |
| Parcial | Parte do requisito falta e precisa de decisão ou de requisito novo. |
| Lacuna | Não previsto. Precisa de requisito novo (propostas abaixo). |
| Infraestrutura | Depende do perfil de implantação (mídia física, condições ambientais): cabe ao órgão ou ao provedor e entra no aceite do perfil e nos runbooks. |
| Não se aplica | Sem relevância para o produto. |

## Resultado

| Situação | Obrigatórios | Todos |
| --- | ---: | ---: |
| Atendido | 85 | 163 |
| Previsto, a detalhar | 122 | 177 |
| Parcial | 27 | 32 |
| Lacuna | 0 | 6 |
| Infraestrutura | 5 | 12 |
| Não se aplica | 0 | 1 |
| **Total** | **239** | **391** |

Leitura: a arquitetura cobre bem segurança, criptografia, assinatura, pesquisa, fluxo de trabalho, disponibilidade e interoperabilidade. As lacunas obrigatórias se concentram em quatro temas: **documentos não digitais e híbridos**, **procedimentos de protocolo** (volumes, juntada, desentranhamento etc.), **preservação digital** e **trilha de acesso**. Nenhuma lacuna exige mudar a arquitetura; todas cabem em requisitos novos e em duas ADRs.

## Requisitos novos (incorporados na v0.9.3)

Os requisitos abaixo foram aprovados e estão nas seções 6 e 7 do documento principal, com o marco detalhado lá. O RF-ARQ-12 começa no M0 (negativas de acesso), por causa do ADR 0043. A segregação de funções virou o RF-ORG-06 (M1).

| ID | Requisito | e-ARQ | Marco |
| --- | --- | --- | --- |
| RF-ARQ-08 | Documentos e processos **não digitais e híbridos**: registro com metadados e localização, mesma classificação e temporalidade dos digitais, híbrido tratado como unidade indivisível, controle de movimentação, pedido e reserva de consulta, exportação de metadados e destinação com confirmação da parte física | 2.1.1, 2.4, 3.2.13, 3.3.8, 3.4, 5.5, 7.10 | M5, com registro básico no M2: o SEI guarda a via física de documentos externos em localizadores (caixas) no módulo Arquivamento, e o migrador (M9) precisa trazê-los |
| RF-ARQ-09 | **Volume lógico** do processo: transparente quando único; abertura, encerramento automático do anterior, herança de metadados e proibição de reabertura para inclusão | 5.4 | M2 (entidade) / M5 (regras) |
| RF-TRB-12 | **Procedimentos de protocolo**: juntada por anexação e por apensação, desapensação, desentranhamento, desmembramento, encerramento arquivístico (distinto de concluir na unidade), desarquivamento; numeração sequencial das peças sem falha e sem renumeração; aviso de documento duplicado pelo hash | 5.2, 5.3 | M2 |
| RF-TRB-13 | **Índice e PDF do processo**: lista imprimível das peças, lista imprimível do resultado de pesquisa e PDF único do processo completo | 4.3.12, 4.3.13, 4.3.15 | M2 (índice) / M6 |
| RF-TRB-14 | **Espera por documento** no roteiro: a tarefa fica suspensa aguardando um documento e prossegue sozinha quando ele chega | 6.1.14 | M2 |
| RF-DOC-09 | **Captura de e-mail** (.eml e .msg) como documento externo: cabeçalhos, nome e endereço do remetente, destinatários, data de transmissão e anexos como componentes digitais | 2.3, 12.1.18 | M3 |
| RF-DOC-10 | **Verificações na captura**: antivírus; identificação de formato (registro PRONOM) e registro de dependência de software fora da política de formatos; validação de assinatura e de carimbo do tempo de documento externo, com resultado gravado em metadados e aviso quando não for verificável; status de transmissão (minuta, original, cópia) | 2.5.5, 2.6.5, 6.2.1, 7.5.3–7.5.4, 7.6.2–7.6.3, 7.11.1 | M3 / M4 |
| RF-ARQ-10 | **Preservação digital**: verificação periódica de fixidez de todos os objetos com relatório e histórico; reparo a partir de réplica; eventos e metadados de preservação por componente (modelo PREMIS, como o próprio e-ARQ adota); plano de obsolescência com migração preventiva de formatos | 8.2.2–8.2.7, 8.3.1, 8.3.6, 9.3.5 | M5 |
| RF-ARQ-11 | **Exportação e eliminação completas**: manter o exportado até a confirmação de importação no destino; relatório de falhas na exportação e na eliminação; subconjunto de metadados mantido após a eliminação, fora da coorte destruída; aviso e suspensão quando houver vínculo com outro processo; bloqueio de eliminação de documento classificado (exige desclassificação antes) | 3.2.7–3.2.10, 3.3.4, 3.3.7, 3.3.10, 7.3.15 | M5 |
| RF-ARQ-12 | **Trilha de acesso**: registrar acesso, tentativa de acesso e acesso negado a documentos e ao sistema, exportações e restaurações; arquivar periodicamente a trilha como documento arquivístico (lote assinado e classificado); alarmes de capacidade e regras de monitoração | 7.4.1, 7.4.8–7.4.11, 7.4.15 | M0 (negativas) / M1 (login) / M2 (leitura) / M5 (arquivamento) / M10 (alarmes) |
| RF-ARQ-13 | **Correção administrativa excepcional**: procedimento para apagar ou corrigir processo, volume ou documento por administrador, com trilha integral, relatório de anomalias e aviso de vínculos antes de concluir | 7.12.3 | M5 |
| RNF-27 | **Modo de manutenção**: após falha sem recuperação automática, o sistema entra em modo de manutenção que bloqueia usuários comuns e permite restaurar ao estado seguro; o mesmo modo é acionado por perda de integridade do controle de acesso | 7.11.3, 7.11.5 | M10 |

Ajustes em itens existentes:

- **Cedar:** regra de segregação de funções que impede papéis com direitos conflitantes na mesma pessoa (7.2.18, obrigatório). Entra no M1.
- **Grau de sigilo:** a v1.0 atende o grau Reservado; Secreto e Ultrassecreto seguem fora da v1.0 por decisão de escopo já registrada. A matriz deve declarar isso em vez de contar como atendido.
- **Marca d’água digital** (7.7.1, obrigatório): decidir se o Jequitibá extrai informação de marca d’água (componente nos `doc-workers`) ou se registra a dispensa quando o órgão não usa marca d’água. Pendência **P-21** (opção conservadora aprovada: dispensa registrada por órgão como padrão; extrator só para quem declarar uso; nada antes do M5).

## ADRs novas (aceitas na v0.9.3)

- **ADR 0042 · Esquema de metadados do e-ARQ v2 como modelo canônico** (`docs/adr/0042-metadados-e-arq-como-modelo-canonico.md`). As entidades do e-ARQ (Documento, Volume, Processo/Dossiê, Componente digital, Classe, Evento de gestão do ciclo de vida, Evento de gestão do processo, Evento de gerenciamento de classe, Evento de preservação e Agente) passam a ter correspondência explícita no domínio. Faltavam `Volume`, o componente digital (`DigitalComponent`) como entidade própria e a tipagem dos quatro grupos de eventos sobre o `audit_ledger`. A exportação OAIS (RF-ARQ-05) sai desse modelo, sem conversão ad hoc.
- **ADR 0043 · Registro de acesso (leitura)** (`docs/adr/0043-registro-de-acesso.md`). A trilha atual grava só mutações. O e-ARQ exige registrar acesso e tentativa de acesso. O volume de leituras é muito maior que o de mutações, então o registro vai numa tabela particionada própria (`access_log`), gravada de forma assíncrona e sem amostragem, com retenção definida pelo órgão e incluída na cadeia de hash do sequenciador (ADR 0029). Negativas de acesso são gravadas sempre.

## Modelo de metadados

O e-ARQ define o esquema em sete grupos (Documento, Eventos de gestão, Classe, Eventos de gerenciamento da classe, Componente digital, Eventos de preservação e Agente), cada elemento obrigatório, obrigatório se aplicável ou facultativo. O mapeamento elemento a elemento para o esquema de dados do Jequitibá é entregável do M5 (arquivo `docs/conformidade/e-arq-v2-metadados.csv`), e a ADR 0042 (aceita na v0.9.3) vale antes do M2, porque `Volume` e os tipos de evento afetam tabelas criadas nesse marco.

## Limites desta matriz

- A situação "Atendido" significa **previsto na arquitetura**, não implementado nem testado. Cada marco atualiza a matriz com a evidência (teste ou tela) que comprova o requisito.
- O e-ARQ é o modelo de requisitos para SIGAD. A guarda permanente após o recolhimento é responsabilidade do RDC-Arq da instituição arquivística; o Jequitibá entrega o pacote OAIS (RF-ARQ-05) e não pretende ser um RDC-Arq.
- Há uma minuta do Conarq de Manual de Interoperabilidade (junho de 2026) ainda não aprovada. Quando for publicada, revisar os capítulos 3.2 e 13.

## Regras de manutenção (para o Claude Code)

1. A matriz é a fonte de verdade da conformidade arquivística. Todo PR que toca `crates/records`, captura, auditoria ou destinação atualiza as linhas afetadas, com a evidência na coluna "Onde".
2. Critério de saída do M5: nenhum requisito **obrigatório** em "Lacuna" ou "Previsto, a detalhar", salvo os que tiverem decisão registrada em ADR ou em `docs/perguntas.md`.
3. Mudança de situação para "Atendido" exige teste automatizado ou roteiro de verificação citado na linha.

## Histórico

| Versão | Mudanças |
| --- | --- |
| 0.1 | Análise inicial sobre a v0.9.2 |
| 0.2 | Apêndice B normativo (P-22). ADRs renumeradas (0041 → 0042, 0042 → 0043) e pendência P-18 → P-21, porque os números já estavam em uso. Link do PDF trocado pelo do Arquivo Nacional. Correções na matriz aprovadas com a v0.9.3: backup e restauração (7.1.1–7.1.9, 8.2.1, 9.3.2) no M10; 9.3.5 como Lacuna no M5 (RF-ARQ-10); 9.3.1 e 9.3.4 como Infraestrutura; 7.9.3 no M3, 7.9.6 no M5 e 7.9.4 como Previsto, a detalhar no M3 |
| 0.3 | Revisão geral de 12/2026 (R-23, R-39, R-40, R-41): 57 linhas "Lacuna" reclassificadas como "Previsto, a detalhar", com o requisito ou a decisão na coluna "Onde" (RF-DOC-09, RF-DOC-10, RF-ARQ-08 a 12, RF-TRB-12, RF-TRB-13, P-21); marcos alinhados à seção 6 do documento de visão; motor declarativo citado em 6.1.11 e 6.1.21; Temporal só a partir do M5 em 6.1.10 e 6.1.18; marcos preenchidos em 8.1.2, 8.1.4, 9.1.2 e 12.1.13; "M2+" padronizado; tabela "Resultado" recalculada |
