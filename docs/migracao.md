# Apêndice A — Migração do SEI para o Jequitibá

19 de dez. de 2026 · Acompanha a versão 0.9.7 do Documento de Visão e Arquitetura (codinome Jequitibá) · Caminho no repositório: `docs/migracao.md`

## A.1 Status e escopo

Este apêndice é **normativo** para os requisitos `RF-CMP-01` a `RF-CMP-07`, a jornada J7 e os marcos M9 e M12. A seção A.11 estende as garantias da migração do SEI à importação de outras origens (`RF-CMP-07`, desde a v0.9.5). Ele substitui a aba "Etapa 2 · Estratégia de migração" do estudo inicial. Em caso de divergência, vale o Documento de Visão e Arquitetura; o agente registra a divergência em `docs/perguntas.md`.

| Escopo | Marco |
| --- | --- |
| SEI 4.x e 5.0 com banco MySQL | M9 |
| SEI 3.x, bases em SQL Server e Oracle | M12 |
| Outras origens (outro sistema, papel e planilhas) pelo importador genérico (A.11) | M9 |
| Módulos locais de órgão | Tratados caso a caso pelo inventário (A.7) |

Requisitos deste apêndice usam o prefixo `MIG-` e, como os demais, precisam de teste que cite o código no nome.

## A.2 Princípios

O órgão precisa poder dizer "sim" sabendo quatro coisas: nada se perde, nada quebra, ninguém para de trabalhar e dá para voltar atrás. A migração é tratada como **produto** (um Migrador automatizado, verificável e reversível que o órgão roda no próprio ritmo), não como projeto artesanal.

1. **Nada se perde, e isso se prova.** Todo processo, documento, assinatura, andamento e permissão chega com hash conferido um a um, e o órgão recebe relatório de reconciliação assinado.
2. **Nada quebra.** NUP, número SEI, links de conferência de autenticidade, URLs da Pesquisa Pública e web services usados por sistemas integrados continuam respondendo (`RF-CMP-01` a `04`).
3. **Ninguém para.** Ensaios ilimitados, convivência com o SEI e corte final curto com sincronização incremental.
4. **Sempre dá para voltar.** O SEI fica em somente leitura durante a garantia, e o retorno é procedimento ensaiado.
5. **Os dados não saem do controle do órgão.** A extração roda na infraestrutura do órgão, cifrada de ponta a ponta.
6. **O servidor se sente em casa.** Mesmo vocabulário e atalhos equivalentes, sem recriar telas do SEI.
7. **A migração é auditável por terceiros** (Arquivo Nacional, CGU, TCU), alinhada ao e-ARQ Brasil e ao RDC-Arq.

**Regra que governa as demais: compatível na borda, novo no núcleo.** Toda tradução do modelo do SEI fica em `crates/compat` e no `migrator-agent`. Nenhuma entidade do `core` ganha campo, estado ou regra só para imitar o SEI.

## A.3 Fases e portões

Cada órgão percorre seis fases. Só avança quando o portão anterior está comprovado por evidência gravada no log de transparência. Até o encerramento, o SEI continua como reserva.

```mermaid
flowchart TB
    F0["0 · Diagnóstico<br/>inventário automático e plano assinado"]
    F1["1 · Espelho<br/>carga inicial + sincronização; servidores ensaiam só em leitura"]
    F2["2 · Piloto por unidades<br/>algumas unidades produzem no Jequitibá; trocam com o SEI pelo Tramita.GOV.BR"]
    F3["3 · Corte do órgão<br/>só o delta final, em horas; prazos prorrogados; SEI em somente leitura"]
    F4["4 · Garantia<br/>SEI intacto em somente leitura; retorno possível pelos gatilhos"]
    F5["5 · Encerramento<br/>SEI desligado; base e manifestos guardados como evidência"]
    F0 -->|"Portão 1: inventário sem bloqueios abertos"| F1
    F1 -->|"Portão 2: reconciliação de 100% em ensaios repetidos"| F2
    F2 -->|"Portão 3: fluxos críticos validados e retorno ensaiado"| F3
    F3 -->|"Portão 4: termo de migração assinado pelo órgão"| F4
    F4 -->|"Portão 5: nenhum gatilho de retorno acionado"| F5
```

| ID | Requisito | Marco |
| --- | --- | --- |
| MIG-01 | O Migrador registra a fase atual de cada órgão e recusa operação de fase seguinte sem a evidência do portão | M9 |
| MIG-02 | Portão 2 exige pelo menos três ensaios consecutivos com reconciliação de 100%, com intervalo mínimo de 7 dias entre o primeiro e o último | M9 |
| MIG-03 | Portão 3 exige ensaio de retorno (A.6) bem-sucedido em homologação | M9 |
| MIG-04 | Portão 4 exige o termo de migração assinado por autoridade do órgão com ICP-Brasil ou gov.br | M9 |

O ritmo é do órgão: um órgão pequeno pode percorrer as fases em semanas; um grande pode ficar meses no espelho e no piloto. Os portões não mudam.

## A.4 Como os dados viajam

```mermaid
flowchart LR
    SEI["SEI do órgão<br/>lido, nunca alterado"] --> AG["migrator-agent<br/>hash por item (algoritmo identificado) + manifesto"]
    AG --> PK["Pacote cifrado<br/>chave do órgão"]
    PK --> CF{"Confere com<br/>o manifesto?"}
    CF -->|"sim"| IM["Importa e traduz<br/>mantém NUP e nº SEI"]
    CF -->|"não"| BL["Lote bloqueado<br/>investigado e refeito"]
    IM --> RC["Reconcilia<br/>item a item, 100%"]
    RC --> TR["Termo e relatório<br/>assinados e auditáveis"]
```

O mesmo fluxo roda na carga inicial, em cada ensaio e no delta do corte.

| ID | Requisito | Marco |
| --- | --- | --- |
| MIG-05 | O `migrator-agent` tem acesso **somente leitura** ao banco e ao repositório de arquivos do SEI, usa credenciais temporárias e é binário assinado; recusa iniciar se a credencial tiver permissão de escrita | M9 |
| MIG-06 | Importação idempotente: reexecutar um lote não duplica nada; cada item tem chave natural (tenant, tipo, identificador SEI) em `legacy_ids` | M9 |
| MIG-07 | Divergência de hash em qualquer item bloqueia o **lote inteiro**, não só o item | M9 |
| MIG-08 | O índice do Solr do SEI não é migrado; a busca do Jequitibá é reconstruída a partir dos documentos importados | M9 |

## A.5 Mapeamento SEI → Jequitibá

| No SEI | No Jequitibá | Regra |
| --- | --- | --- |
| Órgão, unidades (SIP) | `Tenant`, `OrgUnit` | Hierarquia e siglas preservadas; histórico de unidades desativadas importado como vigência encerrada |
| Usuários e perfis (SIP) | `Person`, `RoleAssignment` | Casados por CPF; perfis convertidos em papéis por tabela de equivalência revisada pelo administrador |
| Processo | `Case` | NUP preservado; dono = último atribuído na unidade atual ou, na falta, o chefe da unidade (invariante 1) |
| Documento interno | `Document` + `DocumentVersion` | Conteúdo original do SEI guardado sem alteração como objeto imutável (evidência); representação canônica derivada para leitura e busca |
| Documento externo | `Document` | Binário copiado bit a bit; PDF com assinatura ICP embutida nunca é regerado |
| Assinatura de documento interno | `Signature` com tipo `legacy_sei` + atestado de migração | Ver A.6; não é reassinado nem convertido em PAdES |
| Andamentos | Linha do tempo do `Case` com `origin = migration` | Importados como histórico, não como `AuditEvent` de mutação nova; a importação em si gera `AuditEvent` por lote |
| Nível de acesso e hipótese legal | `AccessLevel` + hipótese legal | Preservados item a item; **nenhum documento muda de nível por efeito da migração** |
| Credenciais de sigiloso | `explicitCredentials` do `Case` | Mesmos credenciados; processos sigilosos migram em lote separado e nunca entram em índices de IA |
| Blocos de assinatura em aberto | `SignatureRequest` pendente | Na fila Assinar dos mesmos signatários |
| Retorno programado, prazos | `Task` + `Deadline` | Prazos preservados ao dia, no calendário do órgão |
| Marcadores, acompanhamento especial | Etiquetas e acompanhamento da pessoa | — |
| Documento avulso | `Document` com identificador próprio | Recebe classificação no ato da importação (sugerida, validada em lote) |
| Base de conhecimento, modelos | `Template` (rascunho) | Revisados pelo administrador antes de publicar |
| Usuários externos | `ExternalParty` ligado à conta gov.br | Casados por CPF/CNPJ; sem CPF válido vão para fila de saneamento sem perder acesso |
| Peticionamento, intimações e procurações (módulo) | Portal (`Summons`, `Representation`) | Intimações em curso mantêm prazo |

**Classificação e temporalidade na importação.** Todo `Case` precisa de `ClassificationClass` antes de nova assinatura (invariante 5). O Migrador sugere classe e prazo com IA; enquanto o arquivista não valida o lote, os documentos ficam na **coorte provisória** (`pending_event`) e nada é elegível para eliminação. Validado o lote, as DEKs são recifradas para as coortes anuais ou permanente (seção 11 do documento principal).

**Tratamento conservador dos casos importados.** A importação, do SEI ou de outra origem (A.11), não fabrica atos: não cria decisões, assinaturas, ciências nem transições que não existam na origem. Os casos importados ficam no modo guiado; o modo controlado (ADR 0047) vale só para casos autuados depois da ativação do tipo no órgão e nunca é ativado retroativamente.

## A.6 Integridade, custódia e reversibilidade

**Cadeia de custódia em seis elos**

1. **Selo na origem:** antes de qualquer cópia, o agente calcula o hash, com o algoritmo identificado (hoje SHA-256, ADR 0042), de cada binário, do conteúdo de cada documento interno e dos metadados, andamentos e assinaturas. Tudo vai para um manifesto assinado pelo órgão (ICP-Brasil) com carimbo do tempo.
2. **Transporte cifrado:** pacote cifrado com chave do órgão (AES-256) sobre TLS 1.3 com troca de chaves híbrida `X25519MLKEM768` (ADR 0044); o Jequitibá só decifra depois de conferir a assinatura do manifesto.
3. **Conferência no destino:** cada item é recalculado e comparado ao manifesto (MIG-07).
4. **Assinaturas preservadas como evidência:** no SEI, a assinatura de documento interno é um registro no banco ligado ao conteúdo, não um PDF assinado. O Migrador leva o conteúdo original, o registro de cada assinatura (quem, quando, cargo, tipo) e o código verificador, e gera um **atestado de migração** por documento, com carimbo do tempo emitido pelo serviço `signer` e assinatura híbrida (clássica + ML-DSA-65, ADR 0044), ligando o registro original ao objeto novo. **Pendência P-06:** validação do atestado com AGU e Arquivo Nacional antes de qualquer corte.
5. **Registro imutável:** manifestos, atestados e relatórios vão para o `audit_ledger` e são ancorados na árvore de Merkle (seção 11).
6. **Termo de migração:** assinado pelo órgão com base no relatório de reconciliação (MIG-04).

**Arquivo ausente ou corrompido no SEI** é detectado no selo de origem e vai para um relatório de **pendências pré-existentes**, para não ser atribuído à migração.

**Reversibilidade**

| ID | Requisito | Marco |
| --- | --- | --- |
| MIG-09 | Janela de garantia: após o corte, o SEI fica intacto em somente leitura por prazo acordado (padrão: 90 dias) | M9 |
| MIG-10 | Exportação de volta: tudo o que for criado no Jequitibá durante a garantia pode ser exportado em pacote compatível com o Tramita.GOV.BR e reimportado no SEI; testado em homologação antes do corte | M9 |
| MIG-11 | Gatilhos de retorno definidos e assinados antes do corte (por exemplo: reconciliação abaixo de 100%, indisponibilidade acima do limite combinado, falha em fluxo crítico) | M9 |
| MIG-12 | Corte por partes: unidades migradas e não migradas trocam processos pelo Tramita.GOV.BR, como órgãos distintos | M9 |
| MIG-13 | Durante o corte, nenhum prazo corre: prorrogação formal com base no registro oficial de indisponibilidade (conferir a norma vigente antes do M9 — regra 8 do documento principal) | M9 |

A saída do Jequitibá também é garantida: exportação completa em pacote OAIS com metadados do e-ARQ (`RNF-19`).

## A.7 Inventário, módulos e integrações

Antes de migrar, o `migrator-agent` entrega um inventário: versão, módulos instalados, tabelas próprias de módulos, sistemas que chamam os web services (pelos logs de acesso), tipos de processo e documento em uso, volume por ano e pontos sem equivalente.

| O que existe no SEI | Destino no Jequitibá |
| --- | --- |
| Peticionamento, intimação e procuração | Função nativa do portal; itens em curso migram com prazos |
| Pesquisa Pública | Nativa, com as mesmas URLs redirecionadas pelo `compat` |
| SEI-IA | Substituído pela IA nativa; histórico de prompts pode ser importado como referência |
| Gestão documental e SIGAD.BR | Gestão arquivística no núcleo; recolhimento por pacote OAIS |
| Tramita.GOV.BR | Conector nativo nos dois sentidos (`RF-CMP-04`) |
| Módulos locais do órgão | Três saídas: configuração nativa, extensão pela API/MCP, ou descontinuação justificada; dados de tabelas do módulo migram como metadados do processo |
| Sistemas integrados por SOAP | Fachada no primeiro dia (`RF-CMP-03`) com data de desligamento; integrações novas só por API e MCP |
| Login LDAP/AD e SIP | Federação com o diretório do órgão e gov.br; perfis convertidos em papéis |

| ID | Requisito | Marco |
| --- | --- | --- |
| MIG-14 | Inventário automático com lista de "pontos sem equivalente"; o portão 1 não abre com item desse tipo sem decisão registrada | M9 |
| MIG-15 | Cada operação SOAP atendida pela fachada tem data de desligamento publicada e uso medido | M9 |

## A.8 Adoção pelas pessoas

- **Ensaio com os próprios dados:** na fase de espelho, cada servidor abre os seus processos reais em somente leitura.
- **Primeiro dia com a mesa arrumada:** processos que eram da pessoa, blocos que esperam a assinatura dela e prazos da semana já organizados.
- **Guia por IA:** perguntas como "onde fica o bloco de assinatura?" levam à função equivalente (tradutor de hábitos, seção 14).
- **Multiplicadores e painel público:** quem já migrou, em quanto tempo e com que reconciliação.
- **Números do próprio órgão para a direção:** tempo médio por tipo de processo antes e depois, assinaturas pendentes, prazos vencidos.

## A.9 Riscos

| Risco | Mitigação |
| --- | --- |
| Bases heterogêneas (versões, bancos, módulos) | Extratores por versão e banco testados contra cópias anonimizadas reais; escopo escalonado (A.1); inventário antes de começar |
| Assinatura sem PDF assinado questionada | Atestado de migração (A.6) e P-06 resolvida antes do piloto |
| Volume de milhões de documentos | Carga inicial em segundo plano por semanas; no corte, só o delta |
| Integração esquecida | Descoberta pelos logs; fachada SOAP no primeiro dia |
| Vazamento no transporte | Agente dentro do órgão, pacote cifrado com chave do órgão, sigilosos em lote separado |
| Herdar vícios do SEI por pressa | Regra "compatível na borda, novo no núcleo"; revisão humana de qualquer mudança no `core` motivada pela migração |
| Acesso ao esquema de dados do SEI | Acordo com TRF4 e MGI; leitura do banco do próprio órgão, que é dono dos dados |

## A.10 Decisões pendentes da migração

- Escolha do órgão piloto (pequeno e recente, ou grande e emblemático).
- Prazo da janela de garantia (padrão proposto: 90 dias).
- P-06: validação do atestado de migração com AGU e Arquivo Nacional.
- Acesso documentado ao esquema de dados das versões a migrar (TRF4 e MGI).

## A.11 Importação de outras origens

Normativa para o `RF-CMP-07` (desde a v0.9.5). Atende o órgão que vem de outro sistema que não o SEI, ou de papel e planilhas. O órgão que não tem acervo digital pode começar pela jornada J8 e registrar o acervo físico pelo `RF-ARQ-08`, sem passar por aqui.

**Formatos de entrada** (P-28; V-51 e V-52):

- **Canônico:** pacote E-ARK SIP (perfil METS, metadados PREMIS) embalado em BagIt. É simétrico ao pacote de saída do recolhimento (`RF-ARQ-05`) e da exportação do tenant (`RNF-19`).
- **Simplificado:** CSV + arquivos, também em BagIt. Um CSV descreve processos, documentos, interessados, níveis de acesso e classes, e cada linha aponta para os arquivos do pacote. O layout é publicado com o importador e validado antes de qualquer gravação.

**O que vale igual ao SEI:**

- A.4: lote conferido contra o manifesto; divergência bloqueia o lote inteiro (MIG-07); importação idempotente por chave natural (MIG-06), com chave de origem própria no lugar do número SEI.
- A.6: selo na origem, transporte cifrado, conferência no destino, registro imutável e termo de importação assinado com base no relatório de reconciliação. O BagIt protege contra corrupção, não contra ataque (V-51); a autenticidade vem da **assinatura do manifesto pelo órgão** (ICP-Brasil, com carimbo do tempo).
- Nenhum documento muda de nível de acesso por efeito da importação. Sigilosos vão em lote separado e nunca entram em índices de IA.
- Classificação: enquanto o arquivista não valida o lote, os documentos ficam na coorte `pending_event`.
- Documentos físicos entram como registro com localização (`RF-ARQ-08`), sem digitalização obrigatória.

**O que não se aplica:** o mapeamento SEI → Jequitibá (A.5), as rotas e identificadores legados do SEI, a fachada SOAP, o atestado de migração das assinaturas do SEI e o inventário de módulos do SEI. Assinaturas digitais embutidas nos arquivos de origem são preservadas bit a bit e validadas como documento externo (`RF-DOC-10`).

| ID | Requisito | Marco |
| --- | --- | --- |
| MIG-16 | O importador genérico aceita E-ARK SIP e CSV + arquivos, ambos em BagIt, e recusa pacote sem manifesto assinado pelo órgão | M9 |
| MIG-17 | O relatório de reconciliação do importador genérico tem o mesmo formato e o mesmo critério de 100% do migrador do SEI | M9 |

