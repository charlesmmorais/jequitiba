# ADR 0047 · Dois modos de tramitação por tipo

- **Status:** aceito pelo revisor humano em 19/12/2026 · [Proposta v0.9.6](../propostas/v0.9.6.md)
- **Relacionados:** ADRs 0048 a 0050; RF-TRB-07, RF-TRB-14, RF-FLX-01 a 05; jornada J2 (só no modo guiado).

**Contexto.** Há processos que exigem flexibilidade para desvios e outros que exigem controle de transições. Tornar obrigatório o roteiro atual mudaria o significado dos pacotes já instalados.

**Decisão.** Adotar `guided` e `controlled` no vínculo do tipo com o órgão. Fixar modo e definição na autuação. No modo controlado, manter uma única etapa ativa por execução e permitir eventos de tarefa, chamada e término. A caixa mostra ação, titular, prazo e impedimento visível. Sem responsável elegível, encaminhar a distribuição ao gestor, sem atribuir a pessoa impedida.

**Paralelismo e a jornada J2.** Como a execução controlada tem uma única etapa ativa e uma única chamada aberta por visita, ela **não** atende a J2 (parecer em paralelo de duas unidades, M2), que precisa de duas chamadas abertas ao mesmo tempo. A J2 continua **só no modo guiado**. Tipo que precise de pareceres em paralelo fica guiado até um ADR futuro introduzir paralelismo no modo controlado.

**Alternativas e consequências.** Converter todos os roteiros quebraria compatibilidade. Criar um núcleo para cada área duplicaria autorização e histórico. A solução escolhida mantém duas experiências de navegação e exige teste de regressão das duas. Complementa RF-TRB-07 e 14.
