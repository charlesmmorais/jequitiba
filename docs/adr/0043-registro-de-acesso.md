# ADR 0043 · Registro de acesso (leituras, tentativas e negativas)

- **Status:** aceito pelo revisor humano em 19/12/2026, com a revisão v0.9.3 do documento de visão (`docs/propostas/v0.9.3.md`). Origem: `docs/conformidade/e-arq-v2.md`, onde aparece como "ADR 0042" (renumerado).
- **Prazo (cumprido):** aprovado antes da fatia F09 do M0, onde o sequenciador e a cadeia de hash são construídos.
- **Relacionados:** ADR 0029 (auditoria em duas etapas), ADR 0042 (metadados do e-ARQ); RF-ARQ-12; e-ARQ 7.4.1 (obrigatório).

## Contexto

A trilha da v0.9.2 (`audit_ledger`) grava só mutações. O e-ARQ 7.4.1 exige registrar também acesso, tentativa de acesso e acesso negado a documentos e ao sistema, além de exportações e restaurações. O volume de leituras é muito maior que o de mutações (RNF-06: 2 mil requisições por segundo por célula), e gravar a leitura na transação de cada consulta pesaria na latência (RNF-05).

## Decisão

1. Leituras, tentativas e negativas vão para uma tabela própria, `access_log`, particionada por mês e com `tenant_id` e RLS como toda tabela de negócio.
2. Gravação **assíncrona e sem amostragem**: a requisição enfileira o registro em memória e um escritor em lote grava no PostgreSQL. Se a fila encher, a requisição espera (pressão de volta), em vez de perder registro.
3. **Negativas são sempre gravadas**, inclusive as que acontecem antes de existir tenant válido (JWT inválido, mTLS recusado). Nesse caso, o registro vai para a partição de plataforma, sem `tenant_id` de órgão.
4. Cada registro tem `tenant_id`, `actor`, `actor_kind`, `acting_via`, `action`, `resource`, `decision` (`allow` ou `deny`), `reason` (política Cedar ou falha de autenticação), `request_id`, `at`, `chain_version` e `hash_alg` (ADR 0042). Nunca guarda conteúdo de documento.
5. O sequenciador do ADR 0029 encadeia `access_log` numa **cadeia própria por tenant**, separada da cadeia de mutações, e as duas raízes entram na mesma árvore de Merkle ancorada. Assim, a leitura não disputa a ordem das mutações, e as duas trilhas continuam verificáveis.
6. Retenção definida pelo órgão, com mínimo configurado pela plataforma. O arquivamento periódico da trilha como documento arquivístico (lote assinado e classificado) entra no M5 (RF-ARQ-12).

## Consequências

- O M0 cria a tabela e grava as negativas de autenticação (F06) e de autorização Cedar (F07). As leituras de documento começam a ser gravadas no M2, quando os documentos existem.
- O sequenciador da F09 passa a tratar duas cadeias por tenant, em vez de uma.
- Mais armazenamento: a retenção e as partições permitem descartar o que passou do prazo do órgão, registrando o descarte na própria trilha.
- O alarme de capacidade da trilha (e-ARQ 7.4.8) entra no M10, com a observabilidade.

## Alternativas descartadas

- Gravar a leitura na mesma transação: aumenta a latência de toda consulta.
- Amostragem de leituras: não atende ao e-ARQ.
- Só logs de aplicação (Loki): não são imutáveis, não entram na cadeia de hash e não são exportáveis como trilha arquivística.
