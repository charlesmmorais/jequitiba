#!/usr/bin/env bash
# CA de desenvolvimento do perfil compose com IDs SPIFFE (ADR 0040; F04 do M0).
#
# - deploy/compose/.pki-ca/ (fora do git, nunca montada em contêiner): chave e
#   certificado da CA (90 dias). Só este script a usa.
# - deploy/compose/.pki/ (fora do git): ca.crt e um par por serviço (7 dias), com o ID
#   SPIFFE no SAN URI (spiffe://<domínio>/<serviço>) e o nome do serviço na rede do
#   compose. Cada contêiner monta só ca.crt e o próprio par (compose.yaml).
# Certificados clássicos (ECDSA P-256), como manda o ADR 0044; a troca de chaves é que
# é híbrida. `localhost` só no certificado da borda, a única porta publicada.
#
# Sem nameConstraints na CA: com qualquer restrição de nome (URI, DNS ou IP), o
# BoringSSL do Envoy 1.40 recusou a cadeia (CERTIFICATE_VERIFY_FAILED), embora o
# OpenSSL 3.5 a aceite (V-70, P-37). Por isso: não instale ca.crt no repositório de
# confiança do sistema nem do navegador.
#
# Uso: gerar-pki.sh [--forcar]. Sem --forcar, só regera o que faltar ou vencer em
# menos de 1 dia.
set -euo pipefail

DOMINIO="${JEQUITIBA_TRUST_DOMAIN:-jequitiba.local}"
BASE="$(cd "$(dirname "$0")/.." && pwd)"
CA="$BASE/.pki-ca"
DIR="$BASE/.pki"
SERVICOS=(envoy core postgres valkey keycloak openbao seaweedfs otel-collector)
FORCAR="${1:-}"

umask 077
mkdir -p "$CA" "$DIR"
chmod 700 "$CA"

valido() { [[ -f "$1" ]] && openssl x509 -checkend 86400 -noout -in "$1" >/dev/null 2>&1; }

if [[ "$FORCAR" == "--forcar" ]] || ! valido "$CA/ca.crt"; then
  openssl ecparam -name prime256v1 -genkey -noout -out "$CA/ca.key"
  openssl req -x509 -new -key "$CA/ca.key" -sha256 -days 90 \
    -subj "/O=Jequitiba (desenvolvimento)/CN=CA de desenvolvimento ${DOMINIO}" \
    -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
    -addext "keyUsage=critical,keyCertSign,cRLSign" \
    -out "$CA/ca.crt"
  FORCAR="--forcar"
fi
install -m 644 "$CA/ca.crt" "$DIR/ca.crt"

for s in "${SERVICOS[@]}"; do
  crt="$DIR/$s.crt"
  if [[ "$FORCAR" != "--forcar" ]] && valido "$crt"; then continue; fi
  san="URI:spiffe://${DOMINIO}/${s},DNS:${s}.jequitiba.internal"
  [[ "$s" == "envoy" ]] && san="$san,DNS:localhost,IP:127.0.0.1"
  ext="$(mktemp)"
  printf '%s\n' "basicConstraints=critical,CA:FALSE" "keyUsage=critical,digitalSignature" \
    "extendedKeyUsage=serverAuth,clientAuth" "subjectAltName=$san" >"$ext"
  openssl ecparam -name prime256v1 -genkey -noout -out "$DIR/$s.key"
  openssl req -new -key "$DIR/$s.key" -subj "/O=Jequitiba (desenvolvimento)/CN=${s}" -out "$DIR/$s.csr"
  openssl x509 -req -in "$DIR/$s.csr" -CA "$CA/ca.crt" -CAkey "$CA/ca.key" -CAcreateserial \
    -CAserial "$CA/ca.srl" -days 7 -sha256 -extfile "$ext" -out "$crt" 2>/dev/null
  rm -f "$ext" "$DIR/$s.csr"
done
# JDBC do Keycloak lê a chave de cliente em PKCS#8 DER.
openssl pkcs8 -topk8 -nocrypt -inform PEM -in "$DIR/keycloak.key" -outform DER -out "$DIR/keycloak.pk8"
# Só desenvolvimento: os serviços rodam com UIDs diferentes e leem o próprio par.
chmod 755 "$DIR"
chmod 644 "$DIR"/*.crt "$DIR"/*.key "$DIR/keycloak.pk8"
# O pgjdbc recusa chave legível por outros: o Keycloak copia a sua para dentro do
# contêiner com 0600 (compose.yaml).
echo "PKI de desenvolvimento em $DIR (CA em $CA; domínio de confiança ${DOMINIO})"
