---
name: nova-migracao
description: Escreve uma migração SQL do Jequitibá (PostgreSQL 18) com RLS obrigatória, no padrão expandir-migrar-contrair. Use sempre que criar ou alterar tabela, view, função ou política em db/migrations/.
---

# Nova migração

`db/migrations/` é caminho crítico (ADR 0041). Toda migração passa pelo verificador de migrações e pelo subagente `revisor-rls`.

1. **Nome:** `db/migrations/AAAAMMDDHHMM_descricao.sql` (UTC), uma mudança lógica por arquivo.
2. **Expandir, migrar, contrair:** a migração precisa funcionar com a versão anterior da aplicação. Remoção ou renomeação só na fase de contração, num pull request posterior, depois que nenhum código usa o nome antigo.
3. **Tabela de negócio**, sempre com `tenant_id uuid NOT NULL` e:

   ```sql
   ALTER TABLE <t> ENABLE ROW LEVEL SECURITY;
   ALTER TABLE <t> FORCE ROW LEVEL SECURITY;
   CREATE POLICY tenant_isolation ON <t>
     USING (tenant_id = current_setting('app.tenant_id')::uuid)
     WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);
   ```

   Tabela de plataforma sem tenant precisa de comentário na migração explicando por quê.
4. **Identificadores:** `uuid` com `DEFAULT uuidv7()` (PostgreSQL 18, V-23).
5. **Views:** `WITH (security_invoker = true)`.
6. **Funções:** nada de `SECURITY DEFINER`, salvo item aprovado em `db/security_definer_allowlist.txt`.
7. **Papéis:** nenhum `GRANT` que dê `BYPASSRLS` ou posse ao papel da aplicação.
8. **Dados derivados de documento:** cifrados com a DEK (`bytea`); índice de busca em tabela `UNLOGGED` só onde a seção 11 prevê.
9. **Trilha:** tabelas de auditoria seguem os ADRs 0029, 0042, 0043 e 0044 (`chain_version`, `hash_alg`, lista `signatures` nas raízes).
10. **Testes:** teste de isolamento com dois tenants para cada tabela nova, mais o teste do RF que motivou a migração, com o código do RF no nome.
11. Rode o verificador (`make check`) e peça a revisão do `revisor-rls` antes de abrir o pull request.
