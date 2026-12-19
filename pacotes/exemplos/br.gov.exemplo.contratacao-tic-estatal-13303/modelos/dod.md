---
id: dod
name: Documento de oficialização da demanda (DOD)
document_type: Documento de oficialização da demanda
locked_header: true
variables:
  - { name: titulo_documento, type: text, required: true, source: package.param.nome_documento_demanda }
  - { name: unidade_requisitante, type: org_unit, required: true, source: case.owner_unit }
  - { name: responsavel_demanda, type: person, required: true, source: context.person }
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: previsto_plano_anual, type: boolean, required: false, source: case.fields.previsto_plano_anual }
  - { name: data_pretendida, type: date, required: true }
sections:
  - { id: necessidade, mandatory: true }
  - { id: resultados, mandatory: true }
  - { id: alinhamento, mandatory: true }
  - { id: prazo, mandatory: true }
---

# {{titulo_documento}}

**Unidade requisitante:** {{unidade_requisitante}}
**Responsável pela demanda:** {{responsavel_demanda}}
**Objeto pretendido:** {{objeto_resumido}}

## 1. Necessidade {#necessidade}

> [!orientacao]
> Descreva o problema de negócio, não a solução. Quem é afetado, desde quando e o que acontece se nada for feito.

## 2. Resultados esperados {#resultados}

## 3. Alinhamento ao planejamento da empresa {#alinhamento}

{{#if previsto_plano_anual}}A demanda está prevista no plano anual de contratações da empresa.{{else}}A demanda não está prevista no plano anual de contratações. Justificativa:{{/if}}

## 4. Data pretendida para a contratação {#prazo}

{{data_pretendida}}
