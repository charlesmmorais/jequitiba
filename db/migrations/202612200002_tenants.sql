-- F05 do M0 · Órgãos (Tenant, seção 5) — tabela de plataforma.
-- Sem coluna tenant_id porque a própria linha é o órgão: a política usa `id`.
-- Criação de órgão é operação administrativa (RF-PLT-08, ADR 0046), não da aplicação.
SET ROLE jequitiba_owner;

CREATE TABLE jequitiba.tenants (
  id         uuid        PRIMARY KEY DEFAULT uuidv7(),
  name       text        NOT NULL CHECK (length(name) BETWEEN 1 AND 300),
  created_at timestamptz NOT NULL DEFAULT now()
);
COMMENT ON TABLE jequitiba.tenants IS
  'plataforma: a linha é o próprio órgão; isolamento por id = app.tenant_id';

ALTER TABLE jequitiba.tenants ENABLE ROW LEVEL SECURITY;
ALTER TABLE jequitiba.tenants FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON jequitiba.tenants
  USING (id = current_setting('app.tenant_id')::uuid)
  WITH CHECK (id = current_setting('app.tenant_id')::uuid);

GRANT SELECT ON jequitiba.tenants TO jequitiba_app;
RESET ROLE;
