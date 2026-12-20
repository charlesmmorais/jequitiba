#!/bin/sh
# O PostgreSQL exige a chave TLS com dono postgres e permissão 0600. A PKI de
# desenvolvimento é montada somente leitura; copia para dentro do contêiner.
set -eu
install -d -o postgres -g postgres -m 700 /var/lib/postgresql/tls
install -o postgres -g postgres -m 600 /pki/postgres.key /var/lib/postgresql/tls/server.key
install -o postgres -g postgres -m 644 /pki/postgres.crt /var/lib/postgresql/tls/server.crt
install -o postgres -g postgres -m 644 /pki/ca.crt /var/lib/postgresql/tls/ca.crt
exec docker-entrypoint.sh "$@"
