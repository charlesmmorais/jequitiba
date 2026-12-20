#!/usr/bin/env bash
# Inicializa o OpenBao do make dev na primeira vez (selo PKCS#11 no SoftHSM: abre sozinho).
# Guarda chaves de recuperação e token raiz de desenvolvimento em deploy/compose/.dev/
# (fora do git, permissão 600). Nunca use este cofre com dado real.
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
SAIDA="$DIR/.dev/openbao-init.json"
bao() { docker exec -e BAO_ADDR=https://127.0.0.1:8200 -e BAO_CACERT=/pki/ca.crt jequitiba-openbao-1 bao "$@"; }
for _ in $(seq 1 60); do
  if estado="$(bao status -format=json 2>/dev/null)" || [[ -n "${estado:-}" ]]; then break; fi
  sleep 1
done
if python3 -c 'import json,sys; sys.exit(0 if json.loads(sys.argv[1])["initialized"] else 1)' "$estado"; then
  echo "cofre já inicializado"; exit 0
fi
mkdir -p "$DIR/.dev"; chmod 700 "$DIR/.dev"
umask 077
bao operator init -recovery-shares=1 -recovery-threshold=1 -format=json > "$SAIDA"
echo "cofre inicializado; credenciais de desenvolvimento em $SAIDA"
