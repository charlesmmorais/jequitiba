#!/usr/bin/env bash
# Teste (a) de unseal do OpenBao: selo PKCS#11 com SoftHSM v2 e o plugin kms-pkcs11,
# como no make dev (F04 do M0; ADR 0028; D-1, V-27; risco R1).
source "$(dirname "$0")/comum.sh"
preparar

PIN="4321"            # sintético, só para o teste
SO_PIN="12345678"     # sintético, só para o teste
docker run --rm --entrypoint sh -v "$TOKENS:/var/lib/softhsm/tokens" "$IMAGEM" -c "
  set -e
  softhsm2-util --init-token --free --label OpenBao --so-pin $SO_PIN --pin $PIN >/dev/null
  openssl rand -out /tmp/k.bin 32
  softhsm2-util --import /tmp/k.bin --import-type aes --token OpenBao --label bao-root-key-aes --id 01 --pin $PIN >/dev/null
  rm -f /tmp/k.bin"
echo "ok: token SoftHSM e chave AES-256 criados"

subir comum.hcl selo-pkcs11.hcl -- -e BAO_HSM_PIN="$PIN"
esperar_api
bao_cli operator init -recovery-shares=1 -recovery-threshold=1 -format=json >/dev/null
for _ in $(seq 1 30); do [[ "$(selado)" == "false" ]] && break; sleep 1; done
afirmar "cofre aberto pelo HSM após a inicialização" false "$(selado)"
afirmar "tipo de selo" pkcs11 "$(bao_cli status -format=json | python3 -c 'import json,sys; print(json.load(sys.stdin)["type"])')"

reiniciar
for _ in $(seq 1 30); do [[ "$(selado)" == "false" ]] && break; sleep 1; done
afirmar "cofre aberto sozinho pelo HSM depois de reiniciar" false "$(selado)"

# Plugin adulterado (binário diferente no lugar do plugin):
# (1) o entrypoint recusa subir;
docker rm -f "$NOME" >/dev/null
falso="$(mktemp)"; head -c 4096 /dev/urandom > "$falso"; chmod 755 "$falso"
set +e
saida="$(docker run --rm -v "$falso:/openbao/plugins/openbao-plugin-kms-pkcs11:ro" "$IMAGEM" version 2>&1)"; codigo=$?
set -e
afirmar "entrypoint recusa plugin com SHA-256 divergente (código de saída)" 1 "$codigo"
afirmar "entrypoint explica a recusa" sim "$(grep -q 'SHA-256 do plugin' <<<"$saida" && echo sim || echo nao)"
# (2) mesmo pulando o entrypoint, o próprio OpenBao confere o sha256sum do bloco plugin
#     e o selo não abre.
docker run -d --name "$NOME" --network "$REDE" --entrypoint bao \
  -v "$RAIZ/deploy/openbao/config:/config:ro" -v "$PKI:/pki:ro" \
  -v "$DADOS:/openbao/data" -v "$TOKENS:/var/lib/softhsm/tokens" \
  -v "$falso:/openbao/plugins/openbao-plugin-kms-pkcs11:ro" -e BAO_HSM_PIN="$PIN" \
  "$IMAGEM" server -config=/config/comum.hcl -config=/config/selo-pkcs11.hcl >/dev/null
sleep 15
if [[ "$(docker inspect -f '{{.State.Running}}' "$NOME")" == "true" ]] && [[ "$(selado 2>/dev/null || echo erro)" == "false" ]]; then
  afirmar "OpenBao recusa plugin adulterado mesmo sem o entrypoint" recusado aberto
fi
afirmar "OpenBao recusa plugin adulterado mesmo sem o entrypoint" sim \
  "$(docker logs "$NOME" 2>&1 | grep -qiE 'sha256|checksum|mismatch' && echo sim || echo nao)"
rm -f "$falso"
echo "PASSOU: unseal PKCS#11"
