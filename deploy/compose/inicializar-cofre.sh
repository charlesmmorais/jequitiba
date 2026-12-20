#!/usr/bin/env bash
# Inicializa o OpenBao do make dev na primeira vez (selo PKCS#11 no SoftHSM: abre sozinho).
# Guarda chaves de recuperação e token raiz de desenvolvimento em
# deploy/compose/.dev/secrets/ (fora do git, permissão 600; a pasta `secrets/` está nas
# regras de leitura negada do agente). Nunca use este cofre com dado real.
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)/.dev/secrets"
SAIDA="$DIR/openbao-init.json"
bao() {
  docker exec -e BAO_ADDR=https://127.0.0.1:8200 -e BAO_CACERT=/pki/ca.crt \
    -e BAO_TLS_SERVER_NAME=openbao.jequitiba.internal jequitiba-openbao-1 bao "$@"
}
estado=""
for _ in $(seq 1 60); do
  # `bao status` sai com 2 quando selado; o JSON vem mesmo assim.
  estado="$(bao status -format=json 2>/dev/null || true)"
  [[ -n "$estado" ]] && break
  sleep 1
done
if [[ -z "$estado" ]]; then
  echo "ERRO: o OpenBao não respondeu; nada foi alterado" >&2
  exit 1
fi
if python3 -c 'import json,sys; sys.exit(0 if json.loads(sys.argv[1])["initialized"] else 1)' "$estado"; then
  echo "cofre já inicializado"; exit 0
fi
if [[ -e "$SAIDA" ]]; then
  echo "ERRO: cofre não inicializado, mas $SAIDA existe; confira antes de seguir (make dev-limpar recomeça do zero)" >&2
  exit 1
fi
mkdir -p "$DIR"; chmod 700 "$DIR" "$(dirname "$DIR")"
umask 077
tmp="$(mktemp "$DIR/.init.XXXXXX")"
bao operator init -recovery-shares=1 -recovery-threshold=1 -format=json > "$tmp"
mv "$tmp" "$SAIDA"
echo "cofre inicializado; credenciais de desenvolvimento em $SAIDA"
