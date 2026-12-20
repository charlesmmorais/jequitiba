-- F05 do M0 · Denylist de sessões (seção 11): fonte de verdade; o Valkey é só cache.
SET ROLE jequitiba_owner;

CREATE TABLE jequitiba.revoked_sessions (
  tenant_id  uuid        NOT NULL REFERENCES jequitiba.tenants (id),
  session_id text        NOT NULL CHECK (length(session_id) BETWEEN 1 AND 200),
  revoked_at timestamptz NOT NULL DEFAULT now(),
  expires_at timestamptz NOT NULL,
  reason     text        NOT NULL CHECK (length(reason) BETWEEN 1 AND 200),
  PRIMARY KEY (tenant_id, session_id)
);

ALTER TABLE jequitiba.revoked_sessions ENABLE ROW LEVEL SECURITY;
ALTER TABLE jequitiba.revoked_sessions FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON jequitiba.revoked_sessions
  USING (tenant_id = current_setting('app.tenant_id')::uuid)
  WITH CHECK (tenant_id = current_setting('app.tenant_id')::uuid);

-- Revogação não se desfaz pela aplicação: sem UPDATE nem DELETE.
GRANT SELECT, INSERT ON jequitiba.revoked_sessions TO jequitiba_app;
RESET ROLE;
