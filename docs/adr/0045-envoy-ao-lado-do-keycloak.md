# ADR 0045 · Envoy ao lado do Keycloak para TLS híbrido (provisório)

- **Status:** aceito pelo revisor humano em 19/12/2026 (P-25, opção c). **Provisório:** removido quando o Keycloak passar sozinho no item 11 da suíte (troca híbrida negociada), qualquer que seja a versão do JDK.
- **Relacionados:** ADR 0044 (transição pós-quântica), ADR 0040 (SPIFFE por perfil); V-40, V-41, V-46, V-47, V-48.

## Contexto

O TLS do Keycloak vem do JDK. A troca de chaves híbrida `X25519MLKEM768` existe no JDK 27 e no JDK 25.0.5 (*backport*); no JDK 21, está prevista para janeiro de 2027 (V-40). A imagem oficial do Keycloak 26.8.3, e também a da `main`, instala `java-21-openjdk-headless` (V-46). Sem medida extra, a conexão Envoy → Keycloak fica clássica e reprova o item 11 da suíte (ADR 0044).

## Decisão

1. Um **Envoy dedicado roda no mesmo namespace de rede do Keycloak**: `network_mode: service:keycloak` no perfil `compose` e contêiner *sidecar* no mesmo pod no `kind`/`k8s-onprem`.
2. Esse Envoy termina o TLS (mTLS SPIFFE, ADR 0040) com `X25519MLKEM768` e encaminha ao Keycloak **só por `localhost`**. O Keycloak não escuta em interface externa.
3. A imagem do Keycloak continua sendo a oficial, sem modificação.
4. **Saída do Keycloak para o PostgreSQL: exceção registrada, com prazo.** Revisto em 19/12/2026 a pedido do revisor.
   - O filtro `postgres_proxy` com `upstream_ssl = REQUIRE` faria esse TLS (V-47). Porém ele é extensão contrib, e as extensões contrib **não têm cobertura da equipe de segurança do Envoy** (V-48). Por isso o projeto não adota a imagem contrib.
   - A conexão Keycloak → PostgreSQL fica com o TLS do próprio Keycloak (JDK 21, troca clássica) e entra na lista de exceções do item 11, com **prazo até 31/03/2027**. O prazo é reavaliado a cada versão do Keycloak e, ao vencer, exige nova decisão do revisor.
   - O *sidecar* da entrada (itens 1 e 2) usa a **imagem padrão** do Envoy, com cobertura de segurança, porque só termina TLS e encaminha.
   - Mitigação até o prazo: a conexão é interna, com mTLS e identidade própria do Keycloak no banco, sem rota para fora da célula.
5. **Remoção:** quando o Keycloak, sem o *sidecar*, passar sozinho no item 11 da suíte, negociando a troca híbrida na entrada e na saída para o PostgreSQL, qualquer que seja a versão do JDK. Cada atualização do Keycloak roda esse teste. O resultado que liberar a remoção é registrado em `docs/verificacao.md`.

## Consequências

- Um contêiner a mais no `compose` e no pod do Keycloak.
- A configuração do *sidecar* é a mesma do Envoy de borda, com outra lista de rotas e identidade SPIFFE própria.
- A suíte de conformidade testa a porta do *sidecar*. A porta do próprio Keycloak não fica exposta e não precisa de exceção.
- A atualização de cada versão do Keycloak inclui rodar o item 11 sem o *sidecar* para saber se ele já pode sair.
- O *sidecar* usa a mesma imagem padrão do Envoy de borda, então não há imagem nova para assinar e acompanhar.
- Até 31/03/2027, a saída Keycloak → PostgreSQL aparece como exceção no relatório do item 11.

## Alternativas descartadas

- Imagem própria do Keycloak sobre JDK 25.0.5: troca uma imagem oficial e mantida por uma nossa, com atualização e assinatura a cargo do projeto.
- Aceitar a conexão clássica como exceção também na entrada: deixa o tráfego de autenticação dos usuários exposto à coleta para decifração futura.
- Imagem contrib do Envoy com `postgres_proxy` para a saída ao PostgreSQL: as extensões contrib não têm cobertura da equipe de segurança do Envoy (V-48).
