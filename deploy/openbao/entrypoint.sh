#!/bin/sh
# Confere o SHA-256 do plugin kms-pkcs11 antes de subir o OpenBao (D-1, V-27).
# Falha fechado: hash divergente impede a inicialização.
set -eu
cd /openbao/plugins
if ! sha256sum -c /openbao/plugins.sha256 >/dev/null; then
  echo "ERRO: SHA-256 do plugin kms-pkcs11 diverge de /openbao/plugins.sha256; OpenBao não sobe." >&2
  exit 1
fi
exec bao "$@"
