---
id: termo-referencia
name: Termo de referência (estatal)
document_type: Termo de referência
locked_header: true
variables:
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: etp, type: document_ref, required: true, source: case.documents.etp }
  - { name: matriz_riscos, type: document_ref, required: true, source: case.documents.matriz-riscos }
  - { name: regulamento_nome, type: text, required: true, source: package.param.regulamento_nome }
  - { name: regulamento_ato, type: text, required: true, source: package.param.regulamento_ato }
  - { name: autoridade_aprovacao, type: text, required: true, source: package.param.autoridade_aprovacao }
# A Lei nº 13.303/2016 não define o conteúdo do termo de referência; as seções seguem a prática
# usual e devem ser ajustadas ao regulamento interno pela camada local do órgão.
sections:
  - { id: objeto, mandatory: true }
  - { id: justificativa, mandatory: true }
  - { id: especificacao, mandatory: true }
  - { id: execucao, mandatory: true }
  - { id: gestao, mandatory: true }
  - { id: medicao, mandatory: true }
  - { id: selecao, mandatory: true }
  - { id: obrigacoes, mandatory: true }
  - { id: sancoes, mandatory: true }
  - { id: integridade, mandatory: false, legal_ref: "Lei nº 13.303/2016, art. 32, V" }
---

# Termo de referência

**Fundamento:** {{regulamento_nome}} ({{regulamento_ato}})
**Estudos técnicos preliminares:** {{etp}}
**Matriz de riscos:** {{matriz_riscos}}
**Aprovação:** {{autoridade_aprovacao}}

## 1. Objeto {#objeto}

{{objeto_resumido}}

> [!orientacao]
> Inclua quantidades, prazo de vigência e condições de prorrogação previstas no regulamento.

## 2. Justificativa {#justificativa}

## 3. Especificação da solução {#especificacao}

## 4. Modelo de execução {#execucao}

## 5. Gestão e fiscalização do contrato {#gestao}

## 6. Critérios de medição, recebimento e pagamento {#medicao}

## 7. Critérios de seleção do fornecedor {#selecao}

> [!orientacao]
> Não informe o valor estimado: ele é sigiloso (art. 34) e consta do orçamento estimado, em documento apartado.

## 8. Obrigações das partes {#obrigacoes}

## 9. Sanções {#sancoes}

## 10. Integridade {#integridade}

> [!orientacao]
> Registre as exigências da política de integridade da empresa aplicáveis à contratação (art. 32, V).
