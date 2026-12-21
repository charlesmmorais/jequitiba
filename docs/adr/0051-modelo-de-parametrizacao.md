# ADR 0051 · Modelo de parametrização (configuração antes de código)

- **Status:** proposto em 21/12/2026 (proposta v0.9.8). Aceito com o merge do revisor humano.
- **Relacionados:** princípio de produto nº 8 (seção 2); ADR 0006 (Cedar); ADR 0037 (pacotes de conteúdo e camada local); ADRs 0047 a 0050 (motor declarativo); RF-PLT-09, RF-PLT-10, RNF-33; `docs/parametrizacao.md`; perguntas P-47 e P-48.

## Contexto

O Jequitibá serve órgãos diferentes, que precisam adaptar o sistema sem depender de desenvolvimento. Os meios já existem, mas soltos:
- pacotes de conteúdo com camada local;
- motor declarativo com modo por órgão e tipo;
- políticas Cedar;
- requisitos isolados, como o nível mínimo de assinatura por tipo documental (RF-ASS-04) e o calendário por órgão (RF-TRB-06).

No SEI, a parametrização técnica e fragmentada é uma das dores do administrador do órgão (seção 4). Sem regra, cada marco tende a resolver uma diferença entre órgãos com código, ou com mais uma tela técnica.

## Decisão

1. **Três camadas, e só três.** Toda diferença de comportamento entre órgãos se resolve por uma destas:
   - **parâmetro do órgão**: valor tipado, alterado nas telas de administração;
   - **pacote de conteúdo**: modelos, tipos, campos, textos e roteiros (ADR 0037);
   - **definição de fluxo**: linguagem fechada `jequitiba.flow/v0.1` (ADR 0048).

   Não existe quarta via: nem SQL, nem script do administrador, nem arquivo de configuração solto, nem *feature flag* sem entrada no catálogo.
2. **Escopos e herança:** plataforma > órgão > unidade.
   - Todo parâmetro tem padrão de plataforma sensato, e o sistema funciona sem configurar nada.
   - O valor efetivo é o do nível mais específico que o define.
   - Cada parâmetro declara em que escopos pode ser definido.
3. **Ciclo de vida:**
   - rascunho;
   - homologação, com prévia do efeito ou teste no ambiente de teste do órgão;
   - publicação versionada;
   - reversão para qualquer versão anterior.

   Cada transição grava `AuditEvent` na mesma transação, com autor, motivo e versão. Publicar é ação autorizada pelo Cedar (`configuration.publish`); se é A3, a P-47 decide (opção conservadora: sim).
4. **Tipado e validado.**
   - Cada parâmetro tem esquema: tipo (booleano, inteiro com faixa, dinheiro em centavos, duração, data, enumeração ou referência a entidade do próprio órgão), padrão, escopos, quem altera (papel), tela e requisito de origem.
   - Valor fora do esquema é recusado na homologação.
   - **Nenhum parâmetro é texto livre que vira lógica:** expressão, regra ou cálculo só entram pela definição de fluxo, que é compilada e validada.
5. **O que não é parametrizável:**
   - isolamento entre órgãos e RLS;
   - bloqueio A3 e canais permitidos;
   - criptografia (algoritmos, TLS interno, coortes e cofre);
   - requisitos obrigatórios do e-ARQ Brasil (Apêndice B);
   - trilha de auditoria e registro de acesso;
   - a existência da segregação de funções (a tabela de conflitos do órgão é parâmetro; a regra não).

   Um **teste de arquitetura** (M1) lê o registro de parâmetros e falha se algum nome, alvo ou tipo tocar essa lista.
6. **Sem novo deploy (RNF-33):** a configuração publicada entra em vigor sem novo deploy e sem reinício, por invalidação de cache por evento, com TTL curto como rede de segurança.
7. **Catálogo único:** `docs/parametrizacao.md` é a referência de engenharia, e a interface publica o catálogo vigente com busca (RF-PLT-10). Parâmetro que não está no catálogo não existe.
8. **Poucos pontos, em linguagem do negócio.** Um parâmetro novo precisa:
   - nomear um comportamento do órgão, e não um detalhe técnico;
   - não duplicar outro parâmetro;
   - caber numa tela de administração por assunto, e não numa tela por parâmetro.

## Consequências

- Cada marco, a partir do M1, só fecha com os seus parâmetros no catálogo (critério de saída transversal da seção 16). O revisor trata como achado importante:
  - comportamento que varia entre órgãos fixo no código;
  - parâmetro de texto livre interpretado;
  - parâmetro que toca a lista do item 5;
  - tela técnica onde cabia um parâmetro em linguagem do negócio.
- O M1 ganha o mecanismo (registro tipado, escopos, ciclo de vida, auditoria e invalidação), o catálogo na interface e os parâmetros de organização.
- Pacotes e fluxos continuam com o ciclo próprio (instalação com prévia e versões imutáveis), que já cumpre os itens 3 e 6. O catálogo os referencia, sem duplicá-los.

## Alternativas descartadas

- **Parametrização livre por tela técnica (modelo do SEI):** é a dor registrada na seção 4.
- **SQL ou script do administrador:** fura o isolamento, a auditoria e a reversão.
- **Parâmetro de texto interpretado (expressões em campo de configuração):** vira linguagem paralela à definição de fluxo, sem validação nem teste.
- **Configuração por arquivo no deploy:** exige reimplantação e não tem trilha por órgão.
