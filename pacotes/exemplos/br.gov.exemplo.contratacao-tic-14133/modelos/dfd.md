---
id: dfd
name: Documento de formalização da demanda (DFD)
document_type: Documento de formalização da demanda
locked_header: true
variables:
  - { name: unidade_requisitante, type: org_unit, required: true, source: case.owner_unit }
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: valor_estimado, type: money, required: true, source: case.fields.valor_estimado }
  - { name: previsto_pca, type: boolean, required: true, source: case.fields.previsto_pca }
  - { name: item_pca, type: text, required: false, source: case.fields.item_pca }
  - { name: data_pretendida, type: date, required: true }
  - { name: responsavel_demanda, type: person, required: true, source: context.person }
---

# Documento de formalização da demanda

**Unidade requisitante:** {{unidade_requisitante}}
**Responsável pela demanda:** {{responsavel_demanda}}

## 1. Necessidade

> [!orientacao]
> Descreva o problema a resolver, não a solução. Diga quem é afetado, desde quando e o que acontece se nada for feito.

## 2. Objeto pretendido

{{objeto_resumido}}

## 3. Alinhamento ao planejamento

{{#if previsto_pca}}A demanda está prevista no plano de contratações anual, item {{item_pca}}.{{else}}A demanda não está prevista no plano de contratações anual. Justificativa:{{/if}}

## 4. Estimativa preliminar de valor

{{valor_estimado}}

## 5. Data pretendida para a contratação

{{data_pretendida}}
