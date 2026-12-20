#!/bin/sh
# Cria, uma vez, o token do SoftHSM e a chave AES-256 do selo do make dev (sintéticos).
set -eu
if softhsm2-util --show-slots 2>/dev/null | grep -q "Label:.*OpenBao"; then
  echo "token OpenBao já existe"; exit 0
fi
softhsm2-util --init-token --free --label OpenBao --so-pin "$SOFTHSM_SO_PIN" --pin "$BAO_HSM_PIN"
openssl rand -out /tmp/k.bin 32
softhsm2-util --import /tmp/k.bin --import-type aes --token OpenBao --label bao-root-key-aes --id 01 --pin "$BAO_HSM_PIN"
rm -f /tmp/k.bin
