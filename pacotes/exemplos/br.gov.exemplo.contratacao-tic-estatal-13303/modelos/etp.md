---
id: etp
name: Estudos técnicos preliminares (estatal)
document_type: Estudos técnicos preliminares
locked_header: true
variables:
  - { name: objeto_resumido, type: text, required: true, source: case.fields.objeto_resumido }
  - { name: dod, type: document_ref, required: true, source: case.documents.dod }
  - { name: regulamento_nome, type: text, required: true, source: package.param.regulamento_nome }
  - { name: regulamento_ato, type: text, required: true, source: package.param.regulamento_ato }
# A Lei nº 13.303/2016 não fixa o conteúdo dos estudos preliminares: ele vem do regulamento
# interno (art. 40). As obrigatoriedades abaixo são um ponto de partida; a camada local do
# órgão deve ajustá-las ao regulamento antes do uso.
sections:
  - { id: necessidade, mandatory: true }
  - { id: requisitos, mandatory: true }
  - { id: alternativas, mandatory: true }
  - { id: quantidades, mandatory: true }
  - { id: estimativa, mandatory: true }
  - { id: parcelamento, mandatory: true, legal_ref: "Lei nº 13.303/2016, art. 32, III" }
  - { id: forma, mandatory: true, legal_ref: "Lei nº 13.303/2016, art. 32, IV; arts. 29 e 30" }
  - { id: conclusao, mandatory: true }
---

# Estudos técnicos preliminares

**Objeto:** {{objeto_resumido}}
**Demanda de origem:** {{dod}}
**Regulamento aplicável:** {{regulamento_nome}} ({{regulamento_ato}})

## 1. Necessidade da contratação {#necessidade}

## 2. Requisitos da solução {#requisitos}

## 3. Alternativas de mercado e solução escolhida {#alternativas}

> [!orientacao]
> Compare as alternativas possíveis (aquisição, subscrição, serviço em nuvem, desenvolvimento, solução interna) pelo critério de maior vantagem competitiva, considerando custos e benefícios (art. 32, II).

## 4. Quantidades e memória de cálculo {#quantidades}

## 5. Estimativa de custo {#estimativa}

> [!orientacao]
> Não escreva valores aqui. O valor estimado fica no documento "Orçamento estimado", que é sigiloso (art. 34). Descreva apenas a metodologia e as fontes da pesquisa de preços.

## 6. Parcelamento do objeto {#parcelamento}

> [!orientacao]
> Diga se o objeto será parcelado para ampliar a participação, sem perda de economia de escala (art. 32, III), ou por que não.

## 7. Forma de contratação {#forma}

> [!orientacao]
> Para bens e serviços comuns, o pregão é a modalidade preferencial (art. 32, IV). Em contratação direta, indique o inciso do art. 29 ou do art. 30.

## 8. Conclusão sobre a viabilidade {#conclusao}
