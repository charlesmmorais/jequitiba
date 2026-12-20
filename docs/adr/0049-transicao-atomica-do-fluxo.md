# ADR 0049 · Transição atômica no núcleo e decisão humana

- **Status:** aceito pelo revisor humano em 19/12/2026 · [Proposta v0.9.6](../propostas/v0.9.6.md)
- **Relacionados:** ADRs 0006, 0007, 0008, 0042, 0043 (registro de acesso), 0044 e 0047; RF-FLX-04; RNF-30.

**Contexto.** Uma tarefa pode ser decidida simultaneamente por duas sessões ou ter suas evidências alteradas entre leitura e confirmação.

**Decisão.** Em cada comando, derivar o contexto do servidor e verificar a identidade e o acesso antes de devolver inclusive um resultado anterior. Para a mesma chave no mesmo escopo, retornar o resultado já confirmado se o conteúdo coincidir. Conteúdo divergente resulta em conflito. Na primeira execução, proteger a revisão da instância e das dependências, conferir poderes atuais, segregação e documentos, avaliar regras e confirmar estado, tarefa, histórico, recibo e outbox na mesma transação.

Reavaliar na confirmação. A3 requer canal humano autorizado e ação explícita. A ausência de `a3` no YAML não reduz a política central. Registrar negativas em trilha que sobreviva à reversão: o `access_log` (ADR 0043). Workers só aplicam eventos técnicos admitidos. Prazos vencidos geram alerta e escalonamento. Não decidem.

**Alternativas e consequências.** Um serviço autônomo ou uma segunda máquina de estados criaria problemas de reconciliação. O desenho conserva os ADRs 0006, 0007, 0008, 0042 e 0044. Mantém agendamento PostgreSQL até M4 e permite delegar esperas ao Temporal em M5, passando apenas identificadores.
