# Catálogo de parametrização

Referência de engenharia do ADR 0051 (configuração antes de código). A interface do órgão publica o catálogo vigente, com busca, a partir do M1 (RF-PLT-10). **Parâmetro que não está aqui não existe.** Cada marco, a partir do M1, só fecha com os seus parâmetros nesta tabela (critério de saída transversal, seção 16).

**Como ler**
- **Camada:**
  - *Parâmetro*: valor tipado nas telas de administração;
  - *Pacote*: pacote de conteúdo, com camada local (ADR 0037);
  - *Fluxo*: definição de fluxo (ADR 0048).
- **Escopo** (do mais geral ao mais específico): Plataforma > Órgão > Unidade. Todo parâmetro tem padrão de plataforma, e o sistema funciona sem configurar nada.
- **Situação:**
  - *Previsto*: já está num RF;
  - **Lacuna**: o comportamento varia entre órgãos, mas não há requisito; precisa entrar no marco indicado ou ser descartado com motivo.

## Organização (M1)

| Parâmetro (linguagem do negócio) | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Estrutura de unidades vem do SIORG ou do cadastro do órgão | Parâmetro (enumeração) | Órgão | Administrador do órgão | Organização | M1 | RF-ORG-01 | Previsto |
| Papéis que não podem ser acumulados pela mesma pessoa (tabela de conflitos) | Parâmetro (pares de papéis) | Órgão | Administrador do órgão | Pessoas e papéis | M1 | RF-ORG-06 | Previsto |
| Exigir segundo fator para administradores | Parâmetro (booleano; padrão: sim; não pode ser desligado para administrador da instalação) | Plataforma > Órgão | Administrador do órgão | Segurança | M1 | RF-PLT-08 | Previsto |
| Assistente de configuração concluído ou pendente | Estado do órgão, não parâmetro | Órgão | — | Assistente | M1 | RF-ORG-07 | Previsto |
| Ciclo de vida, versões e reversão da configuração | Mecanismo | — | — | Configuração | M1 | RF-PLT-09 | Previsto |
| Catálogo publicado com busca | Mecanismo | — | — | Configuração | M1 | RF-PLT-10 | Previsto |

## Trabalho (M2)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Calendário de dias úteis e feriados (nacionais, do órgão e locais) | Parâmetro (datas) | Plataforma > Órgão > Unidade | Administrador do órgão | Prazos e calendário | M2 | RF-TRB-06 | Previsto |
| Suspensão e prorrogação automática de prazos em indisponibilidade | Parâmetro (booleano; padrão: sim) | Órgão | Administrador do órgão | Prazos e calendário | M2 | RF-TRB-06 | Previsto |
| Modo de tramitação por tipo de processo (guiado ou controlado) | Parâmetro (enumeração por tipo) | Órgão | Administrador do órgão | Tipos de processo | M2 | RF-FLX-01 | Previsto |
| Roteiro por tipo de processo | Pacote / Fluxo | Órgão | Administrador do órgão | Tipos de processo | M2 / M3 | RF-TRB-07, RF-FLX-09 | Previsto |
| Escalonamento de tarefa atrasada (a quem e em quanto tempo) | Fluxo | Órgão | Administrador do órgão | Tipos de processo | M2 | RF-FLX-05 | Previsto |
| Nível de acesso padrão por tipo de processo | Parâmetro (enumeração por tipo) | Órgão | Administrador do órgão | Tipos de processo | M2 | — | **Lacuna** |
| Horário de expediente (para prazos em horas) | Parâmetro (horário) | Órgão > Unidade | Administrador do órgão | Prazos e calendário | M2 | — | **Lacuna** |

## Documentos (M3)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Modelos de documento e textos padrão | Pacote (camada local) | Órgão | Administrador do órgão | Modelos | M3 | RF-DOC-01, RF-DOC-08 | Previsto |
| Tipos, campos e checklists de processo | Pacote | Órgão | Administrador do órgão | Tipos de processo | M3 | RF-EXT-01, RF-EXT-02 | Previsto |
| Valores de instalação de um pacote (ex.: nome do órgão no cabeçalho) | Pacote (`install_parameters`) | Órgão | Administrador do órgão | Pacotes | M3 | RF-EXT-01 | Previsto |

## Assinatura (M4)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Nível mínimo de assinatura por tipo documental | Parâmetro (enumeração por tipo) | Plataforma > Órgão | Administrador do órgão | Tipos de documento | M4 | RF-ASS-04 | Previsto |

## Arquivística (M5)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Plano de classificação e tabela de temporalidade | Dado importado (planilha oficial do Arquivo Nacional) | Órgão | Arquivista | Gestão documental | M5 | RF-ARQ-01 | Previsto |
| Uso de marca d'água digital (dispensa registrada como padrão) | Parâmetro (booleano; padrão: dispensa) | Órgão | Arquivista | Gestão documental | M5 | P-21 | Previsto |

## Busca e IA (M6)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Uso de IA ligado ou desligado no órgão e por funcionalidade (resumo, redação, revisão) | Parâmetro (booleanos) | Órgão | Administrador do órgão | IA | M6 | — | **Lacuna** |

## API, MCP e extensões (M7)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Apps externos registrados e escopos aprovados | Parâmetro (lista) | Órgão | Administrador do órgão | Integrações | M7 | RF-EXT-05 | Previsto |
| Clientes MCP permitidos | Parâmetro (lista) | Órgão | Administrador do órgão | Integrações | M7 | ADR 0011 | Previsto |

## Portal (M8)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Formulário de peticionamento por tipo | Pacote | Órgão | Administrador do órgão | Portal | M8 | RF-POR-02 | Previsto |
| Prazo para ciência da intimação | Parâmetro (duração, dentro do limite legal) | Órgão | Administrador do órgão | Portal | M8 | RF-POR-03 | Previsto |

## Operação (M10)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Cotas de processamento, armazenamento e IA | Parâmetro (números) | Plataforma > Órgão | Operador da plataforma | Plano de controle | M10 | RF-PLT-07 | Previsto |
| Funcionalidade nova ligada para o órgão (chave de ativação) | Parâmetro (booleano) | Plataforma > Órgão | Operador e administrador do órgão | Plano de controle | M10 | Seção 15 ("Entrega") | Previsto |

## Aplicativo móvel (M11)

| Parâmetro | Camada | Escopo | Quem altera | Tela | Marco | Requisito | Situação |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Validade do cache offline | Parâmetro (duração) | Órgão | Administrador do órgão | Aplicativo | M11 | RF-MOB-08 | Previsto |

## Preferências pessoais (fora do catálogo do órgão)

Ajustes que a própria pessoa faz, como os canais de notificação (RF-TRB-10, RF-MOB-05). Não são parâmetros do órgão: não passam pelo ciclo de vida do RF-PLT-09, mas também não podem mudar regra de negócio.

## O que não é parametrizável (ADR 0051, item 5)

- isolamento entre órgãos e RLS;
- bloqueio A3 e canais permitidos;
- criptografia;
- requisitos obrigatórios do e-ARQ Brasil;
- trilha de auditoria e registro de acesso;
- a existência da segregação de funções.

O teste de arquitetura do M1 falha se o registro de parâmetros expuser algo desta lista.
