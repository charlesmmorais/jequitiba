# ADR 0048 · Linguagem fechada e distribuição versionada

- **Status:** aceito pelo revisor humano em 19/12/2026 · [Proposta v0.9.6](../propostas/v0.9.6.md)
- **Altera:** alcance do ADR 0036 (manifesto v2); complementa o ADR 0037.
- **Relacionados:** ADRs 0044, 0047, 0049 e 0050; RF-FLX-02, 03, 07 e 09; RF-EXT-01 a 04; V-54.

**Contexto.** O manifesto v1 tem propriedades fechadas e o validador interpreta `contents.workflows` como fases e passos. Um grafo executável precisa de semântica inequívoca.

**Decisão.** Manter v1 e adotar `jequitiba.pacote/v2` com `contents.process_definitions`. O campo lista caminhos relativos para arquivos `jequitiba.flow/v0.1`. Cada pacote continua com um único manifesto. Preservar os roteiros v1 em sua categoria. Leitor sem suporte à versão recusa a instalação e informa a versão exigida. Esta decisão altera o alcance do ADR 0036 e complementa o ADR 0037.

O perfil inicial admite estados `task`, `call` e `end`, ações nomeadas, documentos exigidos, motivo (com citação obrigatória de documento quando o evento declara `reason_cites`), prazo, segregação, referências a regras e expressões `all`, `eq` e `gt`. Igualdade exige tipos iguais. Comparação de ordem usa inteiros. Fato ausente, vencido ou incompatível bloqueia o avanço. Nenhum valor informado pelo cliente substitui o fato validado.

**Tipos de fato.**

| Tipo | Representação | Operações |
| --- | --- | --- |
| Inteiro | inteiro com sinal de 64 bits | `eq`, `gt` |
| Dinheiro | inteiro em **centavos** de real; nunca ponto flutuante | `eq`, `gt` (só entre dinheiro) |
| Data | **dia numérico**: número de dias desde 1970-01-01 no calendário do fuso `America/Sao_Paulo`. Um instante é convertido para o dia em que cai nesse fuso antes de comparar | `eq`, `gt` (só entre datas) |
| Booleano | verdadeiro ou falso | `eq` |
| Texto | identificador ou código exato | `eq` |

**Citação na motivação (`reason_cites`) é verificação estrutural.** O comando traz, além do texto da motivação, o mapa `cites` com o tipo documental e a revisão citada (por exemplo, `"cites": {"parecer": "parecer-02"}`). O servidor confere que cada tipo em `reason_cites` aparece em `cites` e que a revisão citada é **exatamente** a revisão exigida em `requires` no momento da confirmação, a mesma que a decisão examina. Citação ausente, de outro tipo ou de revisão superada recusa o comando. O servidor **nunca** procura a citação no texto da motivação.

**Operadores ausentes de propósito.** `lt` não existe: `a lt b` escreve-se `b gt a`, e um operador a menos reduz a superfície do compilador e dos testes. `any` (disjunção) também não existe no primeiro corte: alternativas viram eventos ou transições distintos, cada um com a sua regra. Assim, o impedimento mostrado à pessoa aponta sempre uma regra específica não atendida. Os dois podem entrar por ADR se um caso real exigir.

Rejeitar chaves duplicadas, campos desconhecidos, aliases, tags, scripts, caminhos externos, referências incompletas, chamadas recursivas e ciclos exclusivamente automáticos. Exigir saída estrutural para terminal e verificar a precedência das etapas de segregação. Limites iniciais por arquivo de 64 KiB, 100 estados, 500 transições, 100 regras e 32 comparações por regra. Limitar chamadas a oito níveis.

**Leitor YAML estrito.** O compilador lê o YAML no nível de eventos e recusa: alias (evento `Alias`), âncora (id de âncora em escalar ou coleção), tag explícita e chave duplicada no mesmo mapeamento. As duas bibliotecas Rust mantidas, `saphyr-parser` e `yaml-rust2`, expõem alias, âncora e tag nos eventos, mas **nenhuma detecta chave duplicada**, então o compilador confere (V-54). A escolha entre as duas é feita na fatia do compilador (M2), com testes das quatro recusas. `serde_yaml` e `serde_yml` estão descartadas porque foram arquivadas (V-54). O validador v1 em Python (`yaml.safe_load`) aceita âncoras e aliases. Seu endurecimento é tratado à parte, sem mudar o formato v1.

**Alternativas e consequências.** Interpretar YAML livre em tempo de execução dificultaria a reprodução de decisões. A compilação antecipada exige esquema novo, diagnósticos por arquivo e testes em CI e na instalação. Não requer um serviço de execução de extensões.
