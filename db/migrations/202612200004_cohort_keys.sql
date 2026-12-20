-- F05 do M0 · Metadados das chaves de coorte (ADR 0014; seção 5, CohortKey).
-- O material das chaves fica no cofre (OpenBao, ADR 0028); aqui só o metadado.
SET ROLE jequitiba_owner;

CREATE TABLE jequitiba.cohort_keys (
  id               uuid        PRIMARY KEY DEFAULT uuidv7(),
  tenant_id        uuid        NOT NULL REFERENCES jequitiba.tenants (id),
  kind             text        NOT NULL CHECK (kind IN ('pending_event', 'annual', 'permanent')),
  cohort           text        NOT NULL CHECK (length(cohort) BETWEEN 1 AND 200),
  vault_key_name   text        NOT NULL CHECK (length(vault_key_name) BETWEEN 1 AND 300),
  -- Lista fechada do crate crypto (ADR 0044): AEAD aceito.
  key_alg          text        NOT NULL CHECK (key_alg IN ('aes-256-gcm')),
  created_at       timestamptz NOT NULL DEFAULT now(),
  destroyed_at     timestamptz,
  UNIQUE (tenant_id, kind, cohort),
  -- A coorte permanente nunca é destruída (ADR 0014).
  CHECK (kind <> 'permanent' OR destroyed_at IS NULL)
);

ALTER TABLE jequitiba.cohort_keys ENABLE ROW LEVEL SECURITY;
ALTER TABLE jequitiba.cohort_keys FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON jequitiba.cohort_keys
  USING (tenant_id = current_setting('app.tenant_id')::uuid)
  WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);

-- Destruição é da credencial de destinação (M5), não da aplicação: sem UPDATE nem DELETE.
GRANT SELECT, INSERT ON jequitiba.cohort_keys TO jequitiba_app;
RESET ROLE;
