# Funções comuns aos testes de unseal do OpenBao (F04 do M0). Usar com `source`.
# Dados e segredos sintéticos: PINs e chaves existem só durante o teste.
set -euo pipefail
RAIZ="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
IMAGEM="${JEQUITIBA_OPENBAO_IMAGE:-jequitiba/openbao:dev}"
PKI="$RAIZ/deploy/compose/.pki"
SUFIXO="teste-$$"
REDE="jequitiba-$SUFIXO"
DADOS="jequitiba-bao-dados-$SUFIXO"
TOKENS="jequitiba-bao-tokens-$SUFIXO"
NOME="jequitiba-bao-$SUFIXO"

limpar() {
  docker rm -f "$NOME" >/dev/null 2>&1 || true
  docker volume rm -f "$DADOS" "$TOKENS" >/dev/null 2>&1 || true
  docker network rm "$REDE" >/dev/null 2>&1 || true
}
trap limpar EXIT

preparar() {
  "$RAIZ/deploy/compose/pki/gerar-pki.sh" >/dev/null
  docker network create "$REDE" >/dev/null
  docker volume create "$DADOS" >/dev/null
  docker volume create "$TOKENS" >/dev/null
  # Volumes novos pertencem a root: entrega ao usuário do OpenBao.
  docker run --rm --user 0 --entrypoint sh -v "$DADOS:/openbao/data" -v "$TOKENS:/var/lib/softhsm/tokens" \
    "$IMAGEM" -c 'chown openbao:openbao /openbao/data /var/lib/softhsm/tokens'
}

# subir <arquivos de config...> [-- variáveis de ambiente extras como -e X=Y]
subir() {
  local args=() envs=()
  while [[ $# -gt 0 && "$1" != "--" ]]; do args+=(-config "/config/$1"); shift; done
  [[ "${1:-}" == "--" ]] && { shift; envs=("$@"); }
  docker run -d --name "$NOME" --network "$REDE" --network-alias openbao.jequitiba.internal \
    -v "$RAIZ/deploy/openbao/config:/config:ro" -v "$PKI:/pki:ro" \
    -v "$DADOS:/openbao/data" -v "$TOKENS:/var/lib/softhsm/tokens" \
    "${envs[@]}" "$IMAGEM" server "${args[@]}" >/dev/null
}

bao_cli() {
  docker exec -e BAO_ADDR=https://127.0.0.1:8200 -e BAO_CACERT=/pki/ca.crt \
    -e BAO_TLS_SERVER_NAME=openbao.jequitiba.internal "$NOME" bao "$@"
}

esperar_api() {
  for _ in $(seq 1 60); do
    if bao_cli status -format=json >/dev/null 2>&1 || [[ $? -eq 2 ]]; then return 0; fi
    sleep 1
  done
  echo "OpenBao não respondeu; log:" >&2
  docker logs "$NOME" 2>&1 | tail -40 >&2
  return 1
}

selado() {
  bao_cli status -format=json 2>/dev/null | python3 -c 'import json,sys; print(str(json.load(sys.stdin)["sealed"]).lower())'
}

afirmar() {  # afirmar <descrição> <esperado> <obtido>
  if [[ "$2" != "$3" ]]; then echo "FALHOU: $1 (esperado $2, obtido $3)" >&2; exit 1; fi
  echo "ok: $1"
}

reiniciar() {
  docker restart "$NOME" >/dev/null
  esperar_api
}
