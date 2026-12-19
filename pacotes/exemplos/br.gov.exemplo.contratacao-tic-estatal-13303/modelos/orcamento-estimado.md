---
id: orcamento-estimado
name: Orçamento estimado do contrato (sigiloso)
document_type: Orçamento estimado
locked_header: true
access_level: restricted
legal_hypothesis: "Sigilo do valor estimado do contrato (Lei nº 13.303/2016, art. 34)"
keeps_access_level_after_events: true      # não fica público com a divulgação da licitação
control_bodies_access: true                # disponível a controle interno e externo, com registro (art. 34, § 3º)
variables:
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: valor_estimado, type: money, required: true, source: case.fields.valor_estimado }
  - { name: sigiloso, type: boolean, required: true, source: case.fields.valor_estimado.sigiloso }
sections:
  - { id: valor, mandatory: true }
  - { id: metodologia, mandatory: true }
  - { id: fontes, mandatory: true }
  - { id: publicidade, mandatory: false }
---

# Orçamento estimado do contrato

**Objeto:** {{objeto_resumido}}

{{#if sigiloso}}**Informação sigilosa** (Lei nº 13.303/2016, art. 34). Acesso restrito à equipe de planejamento, às autoridades do processo e aos órgãos de controle interno e externo, com registro.{{else}}Valor estimado tornado público por decisão justificada na fase de preparação (art. 34, caput, e art. 51, I).{{/if}}

## 1. Valor estimado {#valor}

{{valor_estimado}}

## 2. Metodologia {#metodologia}

## 3. Fontes da pesquisa de preços {#fontes}

## 4. Justificativa da publicidade do valor {#publicidade}

> [!orientacao]
> Preencha só se a empresa decidir tornar o valor público. Sem justificativa, o valor permanece sigiloso.
