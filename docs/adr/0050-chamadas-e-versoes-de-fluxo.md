# ADR 0050 · Chamadas correlacionadas e evolução das instâncias

- **Status:** aceito pelo revisor humano em 19/12/2026 · [Proposta v0.9.6](../propostas/v0.9.6.md)
- **Relacionados:** ADRs 0008 e 0047 a 0049; RF-FLX-06, 07, 09 e 10.

**Contexto.** Pareceres podem chegar fora de ordem e uma nova publicação pode mudar regras enquanto há processos em curso.

**Decisão.** Cada visita a um estado de chamada cria vínculo único com a execução filha do mesmo órgão. Congelar referências das entradas e a versão exata do filho. Conferir o acesso aos documentos antes de disponibilizá-los. Somente o serviço interno aplica o resultado. Preservar respostas atrasadas sem consumi-las em outra visita. Se a entrada mudar durante a espera, marcar a chamada como superada e criar tarefa de regularização para nova consulta. Auditoria independente usa vínculo documental e não suspende o processo examinado.

Publicar versões imutáveis e ativá-las apenas para novos casos. Retirada para novos usos preserva dependências antigas. Suspensão emergencial bloqueia as ações afetadas e abre regularização. Migração individual exige simulação, mapa de estados e prazos, decisão motivada e transação por caso. Proibir migração com chamada aberta. A política de acesso vigente prevalece sobre a versão histórica do fluxo.

**Alternativas e consequências.** Aplicar automaticamente a última definição prejudicaria a reprodução do histórico. Fixar versões exige conservar definições e dependências e testar a recuperação das instâncias. Voltar a ativação anterior não desfaz decisões já confirmadas.
