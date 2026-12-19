# ADR 0040 · Emissão das identidades SPIFFE por perfil de implantação

- **Status:** aceito pelo revisor humano em 19/12/2026, ao aprovar o plano do M0 (pergunta P-10). Entra na `main` pelo pull request da fatia F03, junto com os ADRs 0001–0039.
- **Relacionados:** ADR 0001 (defesa dupla Envoy ↔ `core` com mTLS SPIFFE), ADR 0013 (perfis de implantação), ADR 0023 (portas e adaptadores), ADR 0026 (suíte de conformidade, item 2).

## Contexto

A seção 11 exige comunicação interna por mTLS com identidade SPIFFE, e o `core` só aceita tráfego na porta de borda vindo das identidades autorizadas (`envoy`, `mcp`, `compat`). O documento não diz quem emite os certificados (SVIDs) em cada perfil.

- No Kubernetes (`k8s-onprem`, testado no `kind` desde o M0), o SPIRE emite e renova SVIDs X.509 com atestação de *workload* pelo próprio orquestrador.
- No `compose` (servidor único, sem orquestrador), a atestação de *workload* do SPIRE depende de acesso ao socket do Docker. Isso acrescenta complexidade e expõe uma superfície sensível num perfil pensado para ser simples.

## Decisão

1. **`k8s-onprem` (e o `kind` na esteira):** SPIRE emite e renova os SVIDs X.509 de cada serviço.
2. **`compose`:** uma CA de desenvolvimento gera, na instalação, certificados X.509 com o ID SPIFFE no SAN URI (`spiffe://<domínio-de-confiança>/<serviço>`), um por serviço, com validade curta e renovação por comando de manutenção. A chave da CA não fica em imagem nem no repositório.
3. **O verificador no `core` é o mesmo nos dois perfis:** valida a cadeia contra o *bundle* de confiança configurado, extrai o ID SPIFFE do SAN URI e confere a lista de identidades autorizadas. Nenhum caminho de código depende de qual emissor produziu o certificado.
4. O item 2 da suíte de conformidade (mTLS e rejeição de cabeçalho forjado) roda igual nos dois perfis: conexão sem certificado cliente, certificado de outra CA e ID SPIFFE não autorizado precisam ser recusados.

## Consequências

- O SPIRE entra como dependência nova só no perfil Kubernetes. Versão, recursos e licença serão verificados e registrados em `docs/verificacao.md` na fatia F12, antes de entrar no código (seção 1, regra 8).
- No `compose`, a rotação é por procedimento e não automática. O *runbook* do perfil documenta a renovação e o prazo de validade. Isso é aceitável porque o perfil já tem SLA reduzido e aceite formal (seção 9).
- A proteção da chave da CA de desenvolvimento entra no checklist de instalação do `compose` e na suíte de conformidade (certificado emitido por outra CA é recusado).
- Se o `compose` passar a ter exigência de rotação automática, um novo ADR pode trocar a CA pelo SPIRE também nesse perfil, sem mudar o verificador do `core`.

## Alternativas descartadas

- SPIRE também no `compose`: exige montar o socket do Docker no agente do SPIRE e soma dois contêineres ao perfil mais simples.
- Certificados sem ID SPIFFE no `compose`: obrigaria um segundo verificador no `core` e quebraria a regra de código único entre perfis (ADR 0023).
