---
id: etp
name: Estudo técnico preliminar (ETP)
document_type: Estudo técnico preliminar
locked_header: true
legal_basis: "Lei nº 14.133/2021, art. 18, §§ 1º e 2º"
variables:
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: previsto_pca, type: boolean, required: true, source: case.fields.previsto_pca }
  - { name: item_pca, type: text, required: false, source: case.fields.item_pca }
  - { name: dfd, type: document_ref, required: true, source: case.documents.dfd }
# Seções com "mandatory: true" correspondem aos itens mínimos do art. 18, § 2º (incisos I, IV, VI, VIII e XIII).
# As demais podem ficar sem conteúdo, mas então exigem justificativa (checklist etp-justificativa-ausencia).
sections:
  - { id: s01, inciso: I,    mandatory: true }
  - { id: s02, inciso: II,   mandatory: false }
  - { id: s03, inciso: III,  mandatory: false }
  - { id: s04, inciso: IV,   mandatory: true }
  - { id: s05, inciso: V,    mandatory: false }
  - { id: s06, inciso: VI,   mandatory: true }
  - { id: s07, inciso: VII,  mandatory: false }
  - { id: s08, inciso: VIII, mandatory: true }
  - { id: s09, inciso: IX,   mandatory: false }
  - { id: s10, inciso: X,    mandatory: false }
  - { id: s11, inciso: XI,   mandatory: false }
  - { id: s12, inciso: XII,  mandatory: false }
  - { id: s13, inciso: XIII, mandatory: true }
---

# Estudo técnico preliminar

**Objeto:** {{objeto_resumido}}
**Demanda de origem:** {{dfd}}

## 1. Descrição da necessidade {#s01}

> [!orientacao]
> Item obrigatório. Parta do problema descrito no DFD e mostre o interesse público envolvido.

## 2. Previsão no plano de contratações anual {#s02}

{{#if previsto_pca}}Prevista no plano de contratações anual, item {{item_pca}}.{{else}}Não prevista. Justificativa:{{/if}}

## 3. Requisitos da contratação {#s03}

## 4. Estimativas das quantidades {#s04}

> [!orientacao]
> Item obrigatório. Mostre a memória de cálculo e os documentos que a sustentam.

## 5. Levantamento de mercado {#s05}

> [!orientacao]
> Compare as alternativas possíveis (por exemplo: aquisição, subscrição, serviço em nuvem, desenvolvimento) e justifique a escolhida.

## 6. Estimativa do valor da contratação {#s06}

> [!orientacao]
> Item obrigatório. Registre os preços unitários referenciais e as fontes da pesquisa de preços.

## 7. Descrição da solução como um todo {#s07}

## 8. Justificativa para o parcelamento ou não da contratação {#s08}

> [!orientacao]
> Item obrigatório.

## 9. Resultados pretendidos {#s09}

## 10. Providências prévias à celebração do contrato {#s10}

## 11. Contratações correlatas e interdependentes {#s11}

## 12. Impactos ambientais e medidas mitigadoras {#s12}

## 13. Posicionamento conclusivo sobre a adequação da contratação {#s13}

> [!orientacao]
> Item obrigatório. Diga se a contratação é viável e adequada ao atendimento da necessidade.
