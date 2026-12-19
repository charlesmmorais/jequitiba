---
name: nova-politica-cedar
description: Escreve ou altera uma política Cedar do Jequitibá em policies/, com esquema validado e casos permitidos e negados, incluindo o bloqueio A3 para acting_via ai, mcp e extension. Use sempre que uma ação nova precisar de autorização.
---

# Nova política Cedar

`policies/` é caminho crítico (ADR 0041). Toda ação passa por `authz::check(ctx, action, resource)` (seção 11).

1. **Ação:** nomeie no padrão `recurso.verbo` (ex.: `document.read`, `case.create`) e declare no esquema Cedar em `policies/`.
2. **Política:** permita só o necessário. Leitura entre órgãos só via `activeGrantees` e só para não classificados e não sigilosos (seção 11).
3. **A3:** se a ação tiver efeito jurídico, de permissão ou de aprovação, inclua-a na lista do `forbid` estrutural para `acting_via` ∈ {`ai`, `mcp`, `extension`}. Na dúvida, inclua e registre a pergunta em `docs/perguntas.md`.
4. **Segregação de funções (RF-ORG-06):** o `forbid` com `principal.hasConflictingRoles` vale para toda ação; não crie exceção.
5. **Testes**, em `policies/` ou no teste de autorização do `core`:
   - pelo menos um caso permitido e um negado por regra;
   - cada ação A3 negada para `ai`, `mcp` e `extension`;
   - leitura entre órgãos sem grant, com grant vencido e com grant revogado, todas negadas;
   - pessoa com papéis conflitantes, negada.
6. **Negativas:** confira que o `deny` é gravado no `access_log` com a política que negou (ADR 0043).
7. Valide o esquema (`make check`) e peça a revisão do `revisor-seguranca`.
