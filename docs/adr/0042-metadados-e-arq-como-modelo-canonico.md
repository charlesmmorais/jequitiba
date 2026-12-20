# ADR 0042 · Esquema de metadados do e-ARQ Brasil v2 como modelo canônico

- **Status:** aceito pelo revisor humano em 19/12/2026, com a revisão v0.9.3 do documento de visão (`docs/propostas/v0.9.3.md`). O item 2 inclui o acréscimo pedido na aprovação: algoritmo de hash e de assinatura identificados, por causa da transição pós-quântica (proposta v0.9.4). Origem: `docs/conformidade/e-arq-v2.md`, onde aparece como "ADR 0041" (renumerado: 0041 já existe).
- **Alterado pelo ADR 0044 (19/12/2026):** nas raízes de Merkle, o campo único `sig_alg` foi substituído pela lista `signatures` (`alg`, `key_id`, `value`); a raiz só é válida se todas as assinaturas forem válidas.
- **Prazo (cumprido):** aprovado antes da fatia F09 do M0, que fixa o formato do `audit_ledger` e da cadeia de hash. As tabelas de `Volume` e `DigitalComponent` nascem no M2 e no M3.
- **Relacionados:** ADR 0003 (documento canônico), ADR 0029 (auditoria em duas etapas), ADR 0043 (registro de acesso); RF-ARQ-05, RF-ARQ-09, RF-ARQ-10.

## Contexto

O e-ARQ Brasil v2 (Resolução Conarq nº 50/2022) define um esquema de metadados em sete grupos: Documento, Eventos de gestão, Classe, Eventos de gerenciamento da classe, Componente digital, Eventos de preservação e Agente. As entidades do e-ARQ são Documento, Volume, Processo/Dossiê, Componente digital, Classe, Evento de gestão do ciclo de vida, Evento de gestão do processo, Evento de gerenciamento de classe, Evento de preservação e Agente.

O domínio da v0.9.2 cobre Documento (`Document`/`DocumentVersion`), Processo (`Case`), Classe (`ClassificationClass`) e, em parte, Agente (`Person`, `ExternalParty`). Faltam:

- `Volume`, como subdivisão do processo;
- `DigitalComponent`, como entidade própria (hoje o binário é um atributo do documento);
- a tipagem dos eventos de auditoria nos grupos do e-ARQ.

Sem isso, a exportação OAIS (RF-ARQ-05) teria de converter o modelo na hora, e o mapeamento elemento a elemento do M5 ficaria sem base.

## Decisão

1. Cada entidade do e-ARQ tem correspondência explícita no domínio. Os nomes no código seguem a seção 17 (inglês):

   | e-ARQ | Código | Contexto | Marco |
   | --- | --- | --- | --- |
   | Processo/Dossiê | `Case` | `work` | M2 |
   | Volume | `Volume` (lógico; transparente quando único) | `work` | M2 (tabela) / M5 (regras RF-ARQ-09) |
   | Documento | `Document` + `DocumentVersion` | `docs` | M3 |
   | Componente digital | `DigitalComponent` (arquivo, formato, tamanho, SHA-256, identificador PRONOM, chave no `ObjectStore`) | `docs` | M3 |
   | Classe | `ClassificationClass` | `records` | M5 |
   | Agente | `Person`, `ExternalParty` e agentes de sistema (`system`, `ai`, `extension`) | `org`, `portal`, `platform` | M1 |
   | Eventos (quatro grupos) | `AuditEvent.event_group` | `platform` | M0 |
   | Evento de preservação | `AuditEvent` com `event_group = preservation`, campos no modelo PREMIS | `records` | M5 |

2. O `AuditEvent` ganha, desde o M0:
   - `event_group` ∈ {`lifecycle`, `case_management`, `class_management`, `preservation`, `platform`}. O valor `platform` cobre eventos fora do esquema do e-ARQ (login, chaves, configuração);
   - `actor_kind` ∈ {`person`, `external_party`, `system`, `ai`, `extension`}, ligando o ator ao grupo Agente;
   - `chain_version`: versão do formato canônico do que é encadeado (ADR 0029), para que campos novos não invalidem a verificação dos eventos antigos;
   - `hash_alg`: identificador do algoritmo de hash usado naquele elo (hoje `sha-256`), de um conjunto fechado definido no código.

   As raízes de Merkle levam `chain_version`, `hash_alg` e `sig_alg` (algoritmo da assinatura ou do carimbo do tempo da raiz; vazio até haver carimbo, no M4). O `access_log` (ADR 0043) segue as mesmas regras. Com o algoritmo gravado em cada elo, trocar o algoritmo de hash ou de assinatura **não exige nova versão da cadeia**: o verificador usa o algoritmo de cada registro, e a troca é registrada como evento `platform`.
3. O `ObjectStore` calcula o hash de cada objeto na escrita e o grava como metadado com o identificador do algoritmo (`hash_alg = sha-256` e o valor), devolvendo os dois na leitura de metadados. É a base da fixidez do `DigitalComponent` (RF-ARQ-10). Um algoritmo novo entra ao lado do antigo, sem reescrever os objetos existentes.
4. O mapeamento elemento a elemento (`docs/conformidade/e-arq-v2-metadados.csv`) é entregável do M5. A exportação OAIS sai desse modelo, sem conversão *ad hoc*.

## Consequências

- O M0 muda pouco: as colunas `event_group`, `actor_kind`, `chain_version` e `hash_alg` no `audit_ledger` e no `access_log`, `hash_alg` e `sig_alg` nas raízes, e o hash com algoritmo identificado no `ObjectStore` (ver `docs/propostas/v0.9.3.md`, seção "Impacto no M0 e no M1").
- No M2, `cases` nasce com pelo menos um `Volume`; no M3, `documents` aponta para `DigitalComponent`. Fazer isso desde o início evita migração de dados depois.
- Os nomes do e-ARQ aparecem na interface e na exportação; o código usa os nomes em inglês.

## Alternativas descartadas

- Converter para o esquema do e-ARQ só na exportação: perde metadados que precisam ser capturados no momento do evento (ex.: preservação por componente).
- Tabela de eventos separada por grupo: quebra a cadeia de hash única por tenant (ADR 0029) e duplica o sequenciador.
