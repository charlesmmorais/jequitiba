# ADR 0045 · Envoy ao lado do Keycloak para TLS híbrido (provisório)

- **Status:** aceito pelo revisor humano em 19/12/2026 (P-25, opção c). **Provisório:** removido quando o Keycloak passar sozinho no item 11 da suíte (troca híbrida negociada), qualquer que seja a versão do JDK.
- **Relacionados:** ADR 0044 (transição pós-quântica), ADR 0040 (SPIFFE por perfil); V-40, V-41, V-46, V-47.

## Contexto

O TLS do Keycloak vem do JDK. A troca de chaves híbrida `X25519MLKEM768` existe no JDK 27 e no JDK 25.0.5 (*backport*); no JDK 21, está prevista para janeiro de 2027 (V-40). A imagem oficial do Keycloak 26.8.3, e também a da `main`, instala `java-21-openjdk-headless` (V-46). Sem medida extra, a conexão Envoy → Keycloak fica clássica e reprova o item 11 da suíte (ADR 0044).

## Decisão

1. Um **Envoy dedicado roda no mesmo namespace de rede do Keycloak**: `network_mode: service:keycloak` no perfil `compose` e contêiner *sidecar* no mesmo pod no `kind`/`k8s-onprem`.
2. Esse Envoy termina o TLS (mTLS SPIFFE, ADR 0040) com `X25519MLKEM768` e encaminha ao Keycloak **só por `localhost`**. O Keycloak não escuta em interface externa.
3. A imagem do Keycloak continua sendo a oficial, sem modificação.
4. **Saída do Keycloak para o PostgreSQL:** o mesmo *sidecar* faz esse TLS com o filtro `postgres_proxy` e `upstream_ssl = REQUIRE`, num cluster com transporte `UpstreamStartTlsConfig` (V-47). O Keycloak conecta em `localhost` sem TLS, e o Envoy abre o TLS híbrido até o banco.
   - O filtro é extensão contrib, então o *sidecar* usa a imagem `envoyproxy/envoy:contrib-<versão>`, na mesma versão do Envoy de borda.
   - A F04 testa essa conexão primeiro e registra o resultado em `docs/verificacao.md`.
   - **Só se o teste falhar**, a conexão Keycloak → PostgreSQL entra na lista de exceções do item 11, com prazo.
5. **Remoção:** quando o Keycloak, sem o *sidecar*, passar sozinho no item 11 da suíte, negociando a troca híbrida na entrada e na saída para o PostgreSQL, qualquer que seja a versão do JDK. Cada atualização do Keycloak roda esse teste. O resultado que liberar a remoção é registrado em `docs/verificacao.md`.

## Consequências

- Um contêiner a mais no `compose` e no pod do Keycloak.
- A configuração do *sidecar* é a mesma do Envoy de borda, com outra lista de rotas e identidade SPIFFE própria.
- A suíte de conformidade testa a porta do *sidecar*. A porta do próprio Keycloak não fica exposta e não precisa de exceção.
- A atualização de cada versão do Keycloak inclui rodar o item 11 sem o *sidecar* para saber se ele já pode sair.
- O *sidecar* usa a imagem contrib do Envoy, que traz todas as extensões contrib e uma base Ubuntu. É uma imagem a mais para assinar, ter SBOM e CBOM e atualizar junto com o Envoy de borda.

## Alternativas descartadas

- Imagem própria do Keycloak sobre JDK 25.0.5: troca uma imagem oficial e mantida por uma nossa, com atualização e assinatura a cargo do projeto.
- Aceitar a conexão clássica como exceção até jan/2027: deixa o tráfego de autenticação exposto à coleta para decifração futura.
