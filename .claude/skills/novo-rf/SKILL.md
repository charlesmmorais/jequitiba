---
name: novo-rf
description: Implementa um requisito funcional (RF-xxx) do Jequitibá como fatia vertical (banco, domínio, caso de uso, API, tela e teste) com o teste nomeado pelo RF e um pull request próprio. Use ao começar qualquer RF ou RNF de um marco.
---

# Novo RF (fatia vertical)

1. **Leia o requisito** na seção 6 (ou 7) do documento de visão, as seções de arquitetura que ele toca, o plano do marco em `docs/marcos/` e, se for arquivístico, as linhas da matriz do e-ARQ (Apêndice B).
2. **Fatos externos:** confira em `docs/verificacao.md` as versões e recursos que a fatia usa; reverifique o que tiver mais de 90 dias.
3. **Ramo:** `mN/<nn>-<rf-em-minusculas>-<descricao>` a partir da `main` atualizada.
4. **Camadas**, dentro do contexto certo (`crates/core/src/<contexto>/`):
   - `domain`: entidades e regras puras, sem dependência externa;
   - `app`: caso de uso que recebe `RequestContext`, chama `authz::check` e grava `AuditEvent` na mesma transação;
   - `infra`: repositório com `set_config` de tenant; migração pela skill `nova-migracao`;
   - `api`: rota REST com OpenAPI, erros RFC 9457, `Idempotency-Key` em escrita e `If-Match` em atualização;
   - tela, quando houver, com acessibilidade (axe-core).
5. **Testes:** pelo menos um com o código do RF no nome (ex.: `rf_trb_02_cria_processo_com_dono`), mais o teste de isolamento da rota com outro tenant. Política Cedar nova vai pela skill `nova-politica-cedar`.
6. **Criptografia:** só pelo crate `crypto` (ADR 0044).
7. **Conformidade:** atualize a matriz do e-ARQ se o RF a afetar.
8. **Verificação:** `make check` verde; peça os subagentes de revisão aplicáveis (`revisor-seguranca`, `revisor-rls`, `revisor-arquivistico`).
9. **Pull request:** título com o RF; descrição com o que mudou, como foi testado, suposições (registradas em `docs/perguntas.md`) e o resultado do `make check`. Merge conforme o ADR 0041.
