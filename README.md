<div align="center">

# Jequitibá

**Plataforma de processo administrativo eletrônico para o setor público brasileiro**

Trabalho com dono e prazo · Gestão arquivística no núcleo · IA que prepara, pessoa que decide · Aberto por API e MCP

[Visão e arquitetura](docs/visao-arquitetura.md) · [Decisões (ADRs)](docs/adr/) · [Plano do M0](docs/marcos/M0.md) · [Segurança](SECURITY.md)

</div>

---

> **Situação:** em construção, no **Marco 0 (Fundação)**. A arquitetura está definida: documento de visão v0.9.6, com 50 decisões de arquitetura (ADRs) na seção 10. Os ADRs 0040 a 0050 já têm arquivo em `docs/adr/`; os ADRs 0001 a 0039 ganham arquivo na fatia F03 do M0. A governança do agente (fatia F01) está pronta, e o código começa na fatia F02. Nada aqui está pronto para uso em produção.
>
> **Natureza do projeto:** iniciativa independente de pesquisa e desenvolvimento. Não é produto oficial nem tem endosso de nenhum órgão público. Menções a SEI, gov.br, ICP-Brasil, SIORG, Conarq e Arquivo Nacional descrevem integrações e normas de referência.

## Por que o Jequitibá

O processo eletrônico tirou o papel das repartições, mas deixou problemas estruturais:

- **Trabalho sem dono:** a caixa é da unidade, não da pessoa; prazos e pendências ficam invisíveis.
- **Escrita e assinatura penosas:** editor isolado, sem colaboração, blocos de assinatura espalhados.
- **Gestão arquivística fora do núcleo:** classificação, temporalidade e preservação dependem de esforços paralelos.
- **Plataforma fragmentada:** uma instalação por órgão, sem API aberta nem contingência.

O Jequitibá organiza o **trabalho**, não só os documentos: cada processo tem dono, cada passo tem prazo, cada decisão tem a evidência que a sustenta.

## Princípios

1. **Todo trabalho tem dono e prazo.** Nada fica "na unidade" sem pessoa ou equipe responsável.
2. **A IA prepara, a pessoa decide.** A IA redige, resume, confere e propõe. Atos com efeito jurídico (nível A3) são sempre humanos; nem a IA, nem o MCP, nem extensões podem praticá-los.
3. **Conformidade invisível.** Classificação, temporalidade, nível de acesso e proteção de dados aplicados automaticamente, conforme o **e-ARQ Brasil v2**.
4. **Uma conta, um governo.** O cidadão vê seus processos em todos os órgãos da plataforma com uma conta gov.br.
5. **Aberto por padrão.** Tudo o que a interface faz, a API e o MCP também fazem, com as mesmas permissões.
6. **Compatível por fora, novo por dentro.** Identificadores e endereços do SEI continuam funcionando; nada do modelo antigo entra no núcleo.
7. **Funciona até quando falha.** Modo degradado nativo; nunca voltar para o e-mail.

## O que a plataforma faz

| Área | Capacidades |
| --- | --- |
| **Trabalho** | Caixa pessoal, tarefas com responsável e prazo, encaminhamentos paralelos, roteiros guiados e modo controlado com regras declarativas |
| **Documentos** | Editor com coedição, modelos oficiais, versões, documentos externos com OCR, PDF/A-3a |
| **Assinatura** | gov.br e ICP-Brasil (PAdES), fila única, assinatura em lote, verificador público |
| **Arquivística** | Plano de classificação e temporalidade, documentos físicos e híbridos, destinação, eliminação criptográfica, preservação, exportação OAIS |
| **IA** | Resumo vivo do processo, redação e revisão assistidas com citação das fontes, sugestão de classificação |
| **Integração** | API pública, webhooks, servidor MCP para assistentes de IA, Tramita.GOV.BR |
| **Migração e implantação** | Migrador do SEI com reconciliação completa; importador genérico (E-ARK SIP ou CSV + arquivos, ambos em BagIt); implantação do zero com `jequitiba init` e assistente de configuração |
| **Ecossistema** | Pacotes de conteúdo (tipos, modelos, roteiros) e extensões em WebAssembly isoladas |

## Arquitetura

```mermaid
flowchart LR
    U["Web (PWA) · App móvel · Portal do cidadão"] --> G["Envoy<br/>TLS 1.3 · troca de chaves híbrida"]
    M["Assistentes de IA"] --> G
    G --> K["Keycloak<br/>gov.br · OIDC · SAML"]
    G --> C["core<br/>monólito modular em Rust<br/>Axum · Cedar · RLS"]
    G --> MCP["mcp<br/>(Rust)"]
    MCP --> C
    C --> PG[("PostgreSQL 18<br/>RLS por órgão · trilha de auditoria")]
    C --> OS[("Object storage<br/>Object Lock · cifrado")]
    C --> V["OpenBao<br/>selado por HSM (Shamir no compose)"]
    C --> RW["render-worker<br/>(Typst → PDF/A)"]
    C --> S["signer<br/>(Java · DSS · veraPDF)"]
    C --> AI["ai-gateway<br/>(Rust + vLLM)"]
    C --> X["ext-runner<br/>(Wasm)"]
    PG --> W["workers<br/>(fila no PostgreSQL)"]
    W --> DW["doc-workers<br/>(Python, isolados)"]
```

Pontos centrais do desenho:

- **Isolamento entre órgãos** por Row-Level Security no PostgreSQL e políticas Cedar avaliadas no próprio núcleo.
- **Criptografia por documento** (AES-256-GCM), com chaves agrupadas por coorte de temporalidade: a eliminação arquivística destrói a chave.
- **Trilha de auditoria imutável**, encadeada por hash e ancorada em árvore de Merkle, com algoritmo identificado em cada registro e assinatura híbrida (clássica + ML-DSA) das raízes a partir do M1.
- **Agilidade criptográfica:** troca de chaves híbrida `X25519MLKEM768` desde o M0, com exceções registradas e com prazo, alinhada à transição pós-quântica da ICP-Brasil.
- **Soberania:** dados, réplicas e chaves no Brasil, sob controle do órgão ou do operador nacional.
- **Uma base de código, vários perfis:** `compose` para órgãos pequenos, Kubernetes on-premises, AWS, Azure, GCP e SaaS em células.

Detalhes nas seções 8 a 13 da [visão e arquitetura](docs/visao-arquitetura.md).

## Roteiro

Catorze marcos; cada um entrega software funcionando de ponta a ponta e só termina quando todos os critérios de pronto passam na pipeline.

| Marco | Entrega |
| --- | --- |
| **M0 · Fundação** ← *em andamento* | Monorepo, governança do agente, ambiente local, RLS, Cedar, auditoria, chaves, observabilidade |
| M1 · Organização | Unidades (SIORG), pessoas, papéis e segregação de funções, login gov.br, `jequitiba init`, assistente de configuração |
| M2 · Trabalho | Processos com NUP, tarefas, caixas, prazos, busca básica, níveis de acesso, modo controlado (núcleo) |
| M3 · Documentos | Pacotes, modelos, editor com coedição, documentos externos, consultas correlacionadas |
| M4 · Assinatura | gov.br e ICP-Brasil, PDF/A-3a, fila única, verificador público |
| M5 · Arquivística | Classificação, temporalidade, grau Reservado, destinação, eliminação criptográfica, preservação |
| M6 · Busca e IA | Busca híbrida, resumo vivo, redação assistida |
| M7 · API e MCP | API pública, webhooks, servidor MCP |
| M8 · Portal | Peticionamento, intimação e procurações com conta gov.br |
| M9 · Compatibilidade e migração | Identificadores e rotas do SEI, migrador e importador genérico |
| M10 · Produção do piloto | Produção em um órgão piloto, plano de controle, DR |
| M11 · Aplicativo móvel | Aplicativo React Native |
| M12 · Expansão | Demais perfis de implantação, frota, política N-1, migrador para SEI 3.x, SQL Server e Oracle |
| M13 · Ecossistema | Extensões Wasm, catálogo com certificação, kit do desenvolvedor |

## Estrutura do repositório

```
docs/
  visao-arquitetura.md   Documento normativo: o que construir e como
  migracao.md            Apêndice A: migração do SEI e importação de outras origens
  conformidade/          Apêndice B: matriz de conformidade com o e-ARQ Brasil v2
  adr/                   Decisões de arquitetura
  marcos/                Plano de cada marco
  laboratorio/           Provas experimentais (motor declarativo, cenário M0-P)
  propostas/             Revisões do documento de visão
  perguntas.md           Pendências e suposições em vigor
  verificacao.md         Registro de verificação de fatos e versões externas
pacotes/exemplos/        Pacotes de referência (contratação de TIC: Lei 14.133 e Lei 13.303)
sdk/esquema/             Esquema e validador do formato de pacote
scripts/check.py         Verificação rápida (a mesma dos ganchos e, a partir da F02, da pipeline)
tests/hooks/             Testes dos ganchos do agente
.claude/                 Governança do agente de código (permissões, ganchos, revisores, skills)
.github/CODEOWNERS       Caminhos críticos
```

## Como o projeto é construído

O Jequitibá é desenvolvido por uma equipe enxuta: um responsável humano, que decide e revisa, e agentes de IA (Claude Code), que implementam sob regras explícitas.

- **Documentação primeiro.** O [documento de visão](docs/visao-arquitetura.md) é a fonte normativa. Mudança de rumo exige ADR aprovado por humano.
- **Fato externo exige fonte.** Versões, normas e recursos de terceiros são conferidos em fonte oficial e registrados em [`docs/verificacao.md`](docs/verificacao.md).
- **Fatias verticais pequenas,** cada uma em pull request próprio, citando os requisitos atendidos.
- **Caminhos críticos** (listados no [`.github/CODEOWNERS`](.github/CODEOWNERS): migrações, políticas de acesso, criptografia, cofre de chaves, governança do agente, ADRs, entre outros) só entram com merge humano.
- **Verificação contínua:** formatação, lint, testes, verificador de migrações e validador de pacotes rodam nos ganchos do agente e, a partir da fatia F02, na pipeline de cada pull request.

As regras completas estão no [`CLAUDE.md`](CLAUDE.md), na seção 15 da visão e no [ADR 0041](docs/adr/0041-equipe-de-dois-e-merge-pelo-agente.md).

## Validar um pacote de conteúdo

O formato de pacote já pode ser testado. Na raiz do repositório, com Python 3, `PyYAML` e `jsonschema`:

```bash
python3 sdk/esquema/validar_pacote.py \
  pacotes/exemplos/br.gov.exemplo.contratacao-tic-14133 \
  sdk/esquema/pacote.schema.json
```

## Conformidade e normas de referência

e-ARQ Brasil v2 (Resolução Conarq nº 50/2022) · Lei de Acesso à Informação (LAI) · Lei Geral de Proteção de Dados (LGPD) · Decreto nº 10.278/2020 · DOC-ICP-01.01 da ICP-Brasil · Lei nº 14.133/2021 e Lei nº 13.303/2016 (pacotes de referência)

A conformidade é **prevista na arquitetura** e comprovada marco a marco por testes. A matriz do e-ARQ registra a situação de cada um dos 391 requisitos.

## Segurança

Vulnerabilidades: siga o [SECURITY.md](SECURITY.md). Não abra issue pública para falhas de segurança.

## Licença

A licença ainda não foi definida (pendência P-07). Até lá, o código e a documentação estão publicados para consulta, sem concessão de direitos de uso, cópia ou redistribuição.
