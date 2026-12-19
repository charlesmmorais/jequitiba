# Pacote de referência: contratação de soluções de TIC (Lei nº 14.133/2021)

Pacote de conteúdo do ecossistema Jequitibá no formato `jequitiba.pacote/v1` (seção 19 do Documento de Visão e Arquitetura, v0.9.2). Serve de modelo para quem for publicar pacotes. Não executa código: só declara tipos de processo, roteiros, modelos, checklists, campos e textos.

## O que o órgão ganha ao instalar

- O tipo de processo "Contratação de solução de TIC", restrito como documento preparatório até a publicação do edital.
- Um roteiro em três fases (planejamento, seleção do fornecedor, gestão do contrato), com etapas, documentos esperados e prazos sugeridos.
- Modelos de DFD, ETP (com os 13 incisos do art. 18, § 1º), mapa de gerenciamento de riscos e termo de referência (com as alíneas do art. 6º, XXIII).
- Checklists: os itens mínimos do ETP (art. 18, § 2º) e a justificativa obrigatória para os itens não preenchidos são verificados sem IA; perguntas de qualidade ficam para a revisão assistida, como sugestão.
- Campos estruturados (objeto, categoria, valor estimado em centavos, previsão no plano anual, modalidade, equipe de planejamento) que alimentam modelos, roteiro e checklists.

## Estrutura

| Pasta | Conteúdo |
| --- | --- |
| `pacote.yaml` | Manifesto: identificação, base legal, revisão jurídica, dependências, permissões (nenhuma) e lista de arquivos |
| `tipos/` | Tipo de processo e regras de nível de acesso |
| `roteiros/` | Etapas guiadas (`RF-TRB-07`) |
| `modelos/` | Modelos em Markdown restrito com front matter de variáveis tipadas |
| `checklists/` | Regras determinísticas e perguntas de revisão assistida |
| `campos/` | Esquema JSON dos campos estruturados |
| `textos/` | Textos padrão do editor |

## Convenções do formato

- **Chaves em inglês, textos em português.** As chaves são contrato com o código; os textos são o que o servidor lê.
- **Variáveis:** `{{nome}}` no texto; tipo, obrigatoriedade e origem declarados no front matter. Condicional mínima: `{{#if variavel}}…{{else}}…{{/if}}`. Nada além disso: lógica de verdade vai para uma extensão Wasm declarada como dependência.
- **Seções:** `## Título {#id}`; o front matter diz quais são obrigatórias e de qual dispositivo legal vêm.
- **Orientações:** blocos `> [!orientacao]` aparecem só na edição e são retirados ao congelar o documento em PDF/A.
- **Classe arquivística:** o pacote sugere um rótulo, e o arquivista mapeia para o plano de classificação do próprio órgão antes de concluir a instalação.

## Validação

```bash
python3 sdk/esquema/validar_pacote.py pacotes/exemplos/br.gov.exemplo.contratacao-tic-14133 sdk/esquema/pacote.schema.json
```

Saída esperada: `APROVADO: br.gov.exemplo.contratacao-tic-14133 1.0.0 — 10 arquivos verificados`.

## Aviso

A base legal foi conferida em 19/12/2026 na Lei nº 14.133/2021 e na página da IN SGD/ME nº 94/2022 no portal do Governo Digital. É um pacote de referência do formato: antes de uso em produção, os modelos devem passar pela área jurídica do órgão ou do publicador. Empresas estatais (Lei nº 13.303/2016) precisam de pacote próprio, com o regulamento interno de licitações e contratos.
