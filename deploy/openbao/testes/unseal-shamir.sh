#!/usr/bin/env bash
# Teste (b) de unseal do OpenBao: Shamir com quórum, o modo do compose em produção
# (F04 do M0; ADR 0028). 5 partes, limiar 3: 2 partes não abrem, 3 abrem, e o cofre
# volta selado depois de reiniciar.
source "$(dirname "$0")/comum.sh"
preparar
subir comum.hcl
esperar_api
partes="$(bao_cli operator init -key-shares=5 -key-threshold=3 -format=json | python3 -c 'import json,sys; print(" ".join(json.load(sys.stdin)["unseal_keys_b64"]))')"
read -r -a P <<<"$partes"
afirmar "cinco partes geradas" 5 "${#P[@]}"
afirmar "selado logo após a inicialização" true "$(selado)"
bao_cli operator unseal "${P[0]}" >/dev/null
bao_cli operator unseal "${P[3]}" >/dev/null
afirmar "duas partes não abrem o cofre" true "$(selado)"
bao_cli operator unseal "${P[4]}" >/dev/null
afirmar "três partes abrem o cofre" false "$(selado)"
reiniciar
afirmar "o cofre volta selado depois de reiniciar" true "$(selado)"
echo "PASSOU: unseal Shamir 5/3"
