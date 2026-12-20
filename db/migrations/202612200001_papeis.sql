-- F05 do M0 · Papéis do banco (seção 11, item 4; ADR 0002).
-- jequitiba_owner: dono de todos os objetos; só as migrações o usam. Sem LOGIN.
-- jequitiba_app:   papel da aplicação. Sem BYPASSRLS, sem SUPERUSER e sem posse de
--                  tabela; recebe só os GRANTs de cada tabela. A senha é definida fora
--                  das migrações (implantação ou make dev), nunca aqui.
-- Papéis são do cluster: criação idempotente para reaplicar em bancos novos.
DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'jequitiba_owner') THEN
    CREATE ROLE jequitiba_owner NOLOGIN NOSUPERUSER NOBYPASSRLS NOCREATEROLE NOCREATEDB;
  END IF;
  IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'jequitiba_app') THEN
    CREATE ROLE jequitiba_app LOGIN NOSUPERUSER NOBYPASSRLS NOCREATEROLE NOCREATEDB NOINHERIT;
  END IF;
END
$$;

CREATE SCHEMA IF NOT EXISTS jequitiba AUTHORIZATION jequitiba_owner;
REVOKE ALL ON SCHEMA public FROM PUBLIC;
REVOKE ALL ON SCHEMA jequitiba FROM PUBLIC;
GRANT USAGE ON SCHEMA jequitiba TO jequitiba_app;
