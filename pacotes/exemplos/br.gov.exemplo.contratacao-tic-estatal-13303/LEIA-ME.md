# Pacote de referência: contratação de soluções de TIC em empresa estatal (Lei nº 13.303/2016)

Variante para empresas públicas e sociedades de economia mista do pacote `br.gov.exemplo.contratacao-tic-14133`, no mesmo formato `jequitiba.pacote/v1`. Não executa código.

## Diferenças em relação ao pacote da Lei nº 14.133/2021

| Ponto | Lei nº 14.133/2021 | Este pacote (Lei nº 13.303/2016) |
| --- | --- | --- |
| Valor estimado | Público, salvo orçamento sigiloso decidido no caso | **Sigiloso por padrão** (art. 34); tornar público exige justificativa na preparação; acesso garantido a controle interno e externo (§ 3º) |
| Onde fica o valor | Documento separado juntado ao processo | Documento "Orçamento estimado" com nível restrito, que **não** fica público com a divulgação da licitação |
| Conteúdo do ETP e do TR | Fixado na lei (art. 18 e art. 6º, XXIII) | A lei não fixa: vem do regulamento interno de cada estatal (art. 40). O pacote traz seções usuais, ajustáveis na camada local |
| Riscos | Mapa de gerenciamento de riscos | **Matriz de riscos** como cláusula do contrato (art. 42, X, e art. 69, X) |
| Modalidade | Definida no ETP e no TR | Pregão preferencial para bens e serviços comuns (art. 32, IV); outro procedimento exige justificativa |
| Fases | Planejamento, seleção, contrato | Preparação e as fases do art. 51 (divulgação, propostas, julgamento, efetividade, negociação, habilitação, recursos, adjudicação, homologação); trilha própria para contratação direta (arts. 29 e 30) |
| Documento inicial | DFD | DOD por padrão; o nome é parâmetro de instalação |

## Parâmetros de instalação

Ao instalar, o administrador da empresa informa:

| Parâmetro | Exemplo de uso |
| --- | --- |
| `regulamento_nome` | Nome do regulamento interno de licitações e contratos, citado no ETP e no TR |
| `regulamento_ato` | Ato de aprovação ou identificação da versão vigente do regulamento |
| `autoridade_aprovacao` | Cargo que aprova o planejamento, conforme o regulamento |
| `nome_documento_demanda` | Nome do documento que inicia a demanda (padrão: "Documento de oficialização da demanda") |

Depois de instalar, a camada local deve alinhar ao regulamento interno as seções e obrigatoriedades do ETP e do TR, os prazos sugeridos do roteiro e as alçadas de aprovação.

## Validação

```bash
python3 sdk/esquema/validar_pacote.py pacotes/exemplos/br.gov.exemplo.contratacao-tic-estatal-13303 sdk/esquema/pacote.schema.json
```

Saída esperada: `APROVADO: br.gov.exemplo.contratacao-tic-estatal-13303 1.0.0 — 11 arquivos verificados`.

## Aviso

Dispositivos conferidos em 19/12/2026 no texto da Lei nº 13.303/2016 publicado no Planalto. Pacote de referência do formato: antes de uso em produção, a área jurídica da empresa deve revisar modelos, checklists e a aderência ao regulamento interno vigente.
