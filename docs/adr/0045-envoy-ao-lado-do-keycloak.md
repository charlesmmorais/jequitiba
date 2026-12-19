# ADR 0045 · Envoy ao lado do Keycloak para TLS híbrido (provisório)

- **Status:** aceito pelo revisor humano em 19/12/2026 (P-25, opção c). **Provisório:** removido quando a imagem oficial do Keycloak trouxer o JDK 25.
- **Relacionados:** ADR 0044 (transição pós-quântica), ADR 0040 (SPIFFE por perfil); V-40, V-41, V-46.

## Contexto

O TLS do Keycloak vem do JDK. A troca de chaves híbrida `X25519MLKEM768` existe no JDK 27 e no JDK 25.0.5 (*backport*); no JDK 21, está prevista para janeiro de 2027 (V-40). A imagem oficial do Keycloak 26.8.3, e também a da `main`, instala `java-21-openjdk-headless` (V-46). Sem medida extra, a conexão Envoy → Keycloak fica clássica e reprova o item 11 da suíte (ADR 0044).

## Decisão

1. Um **Envoy dedicado roda no mesmo namespace de rede do Keycloak**: `network_mode: service:keycloak` no perfil `compose` e contêiner *sidecar* no mesmo pod no `kind`/`k8s-onprem`.
2. Esse Envoy termina o TLS (mTLS SPIFFE, ADR 0040) com `X25519MLKEM768` e encaminha ao Keycloak **só por `localhost`**. O Keycloak não escuta em interface externa.
3. A imagem do Keycloak continua sendo a oficial, sem modificação.
4. **Saída do Keycloak para o PostgreSQL:** o *sidecar* não protege essa conexão sozinho. Na F04, verificar na documentação oficial do Envoy e do PostgreSQL se o mesmo Envoy pode fazer o TLS de saída para o PostgreSQL (filtro `postgres_proxy` com TLS ao *upstream*, ou TLS direto do PostgreSQL 17+). Se der, o Keycloak conecta em `localhost` sem TLS e o Envoy faz o TLS híbrido até o banco. Se não der, a conexão Keycloak → PostgreSQL entra na lista de exceções do item 11 com prazo, até a remoção deste ADR.
5. **Remoção:** quando a imagem oficial do Keycloak trouxer o JDK 25 (verificado no Dockerfile oficial e registrado em `docs/verificacao.md`), o *sidecar* sai e o Keycloak volta a terminar o TLS diretamente.

## Consequências

- Um contêiner a mais no `compose` e no pod do Keycloak.
- A configuração do *sidecar* é a mesma do Envoy de borda, com outra lista de rotas e identidade SPIFFE própria.
- A suíte de conformidade testa a porta do *sidecar*. A porta do próprio Keycloak não fica exposta e não precisa de exceção.
- A atualização de cada versão do Keycloak inclui conferir o JDK da imagem oficial.

## Alternativas descartadas

- Imagem própria do Keycloak sobre JDK 25.0.5: troca uma imagem oficial e mantida por uma nossa, com atualização e assinatura a cargo do projeto.
- Aceitar a conexão clássica como exceção até jan/2027: deixa o tráfego de autenticação exposto à coleta para decifração futura.
