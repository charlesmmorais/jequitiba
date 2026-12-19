---
id: termo-referencia
name: Termo de referência (TR)
document_type: Termo de referência
locked_header: true
legal_basis: "Lei nº 14.133/2021, art. 6º, XXIII"
variables:
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: etp, type: document_ref, required: true, source: case.documents.etp }
  - { name: mapa_riscos, type: document_ref, required: false, source: case.documents.mapa-riscos }
  - { name: valor_sigiloso, type: boolean, required: true, source: case.fields.valor_estimado.sigiloso }
sections:
  - { id: a, alinea: a, mandatory: true }
  - { id: b, alinea: b, mandatory: true }
  - { id: c, alinea: c, mandatory: true }
  - { id: d, alinea: d, mandatory: true }
  - { id: e, alinea: e, mandatory: true }
  - { id: f, alinea: f, mandatory: true }
  - { id: g, alinea: g, mandatory: true }
  - { id: h, alinea: h, mandatory: true }
  - { id: i, alinea: i, mandatory: true }
  - { id: j, alinea: j, mandatory: true }
---

# Termo de referência

**Estudo técnico preliminar:** {{etp}}
**Mapa de riscos:** {{mapa_riscos}}

## 1. Definição do objeto {#a}

{{objeto_resumido}}

> [!orientacao]
> Inclua natureza, quantitativos, prazo do contrato e, se for o caso, a possibilidade de prorrogação.

## 2. Fundamentação da contratação {#b}

> [!orientacao]
> Remeta ao estudo técnico preliminar ou, se ele for sigiloso, ao extrato das partes que não o são.

## 3. Descrição da solução como um todo {#c}

> [!orientacao]
> Considere todo o ciclo de vida do objeto.

## 4. Requisitos da contratação {#d}

## 5. Modelo de execução do objeto {#e}

## 6. Modelo de gestão do contrato {#f}

## 7. Critérios de medição e de pagamento {#g}

## 8. Forma e critérios de seleção do fornecedor {#h}

## 9. Estimativas do valor da contratação {#i}

{{#if valor_sigiloso}}Orçamento sigiloso: os valores constam de documento apartado com acesso restrito.{{else}}Os preços unitários referenciais, as memórias de cálculo e os documentos de suporte constam de documento separado juntado ao processo.{{/if}}

## 10. Adequação orçamentária {#j}
