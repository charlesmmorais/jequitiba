-- Bancos do make dev (F04 do M0). Senhas sintéticas, só de desenvolvimento local.
-- Os papéis da aplicação (sem BYPASSRLS e sem posse das tabelas) chegam na F05.
CREATE ROLE keycloak LOGIN PASSWORD 'keycloak-dev-somente-local';
CREATE DATABASE keycloak OWNER keycloak;
CREATE DATABASE jequitiba;
