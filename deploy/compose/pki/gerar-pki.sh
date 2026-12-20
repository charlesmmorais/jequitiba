#!/usr/bin/env bash
# CA de desenvolvimento do perfil compose com IDs SPIFFE (ADR 0040; F04 do M0).
#
# Gera em deploy/compose/.pki/ (fora do git): a CA (90 dias) e um certificado por
# serviço (7 dias) com o ID SPIFFE no SAN URI, spiffe://<domínio>/<serviço>, e os
# nomes DNS do serviço na rede do compose. Certificados de autenticação clássicos
# (ECDSA P-256), como manda o ADR 0044; a troca de chaves é que é híbrida.
#
# Uso: gerar-pki.sh [--forcar]. Sem --forcar, só regera o que faltar ou vencer em
# menos de 1 dia. A chave da CA nunca vai para imagem nem para o repositório.
#
# Sem nameConstraints na CA: com qualquer restrição de nome (URI, DNS ou IP), o
# BoringSSL do Envoy 1.40 recusou a cadeia (CERTIFICATE_VERIFY_FAILED), embora o
# OpenSSL 3.5 a aceite. Ver P-37 em docs/perguntas.md.
set -euo pipefail

DOMINIO="${JEQUITIBA_TRUST_DOMAIN:-jequitiba.local}"
DIR="$(cd "$(dirname "$0")/.." && pwd)/.pki"
SERVICOS=(envoy core postgres valkey keycloak openbao seaweedfs otel-collector)
FORCAR="${1:-}"

mkdir -p "$DIR"
chmod 700 "$DIR"
umask 077

valido() { [[ -f "$1" ]] && openssl x509 -checkend 86400 -noout -in "$1" >/dev/null 2>&1; }

if [[ "$FORCAR" == "--forcar" ]] || ! valido "$DIR/ca.crt"; then
  openssl ecparam -name prime256v1 -genkey -noout -out "$DIR/ca.key"
  openssl req -x509 -new -key "$DIR/ca.key" -sha256 -days 90 \
    -subj "/O=Jequitiba (desenvolvimento)/CN=CA de desenvolvimento ${DOMINIO}" \
    -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
    -addext "keyUsage=critical,keyCertSign,cRLSign" \
    -out "$DIR/ca.crt"
  FORCAR="--forcar"
fi

for s in "${SERVICOS[@]}"; do
  crt="$DIR/$s.crt"
  if [[ "$FORCAR" != "--forcar" ]] && valido "$crt"; then continue; fi
  openssl ecparam -name prime256v1 -genkey -noout -out "$DIR/$s.key"
  ext="$(mktemp)"
  cat >"$ext" <<CONF
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth,clientAuth
subjectAltName=URI:spiffe://${DOMINIO}/${s},DNS:${s}.jequitiba.internal,DNS:localhost,IP:127.0.0.1
CONF
  openssl req -new -key "$DIR/$s.key" -subj "/O=Jequitiba (desenvolvimento)/CN=${s}" -out "$DIR/$s.csr"
  openssl x509 -req -in "$DIR/$s.csr" -CA "$DIR/ca.crt" -CAkey "$DIR/ca.key" -CAcreateserial \
    -days 7 -sha256 -extfile "$ext" -out "$crt"
  rm -f "$ext" "$DIR/$s.csr"
done
# Leitura pelos contêineres (usuários sem privilégio, UIDs diferentes): chaves de
# serviço legíveis (só desenvolvimento, validade de 7 dias); a chave da CA não.
chmod 644 "$DIR"/*.crt
chmod 644 "$DIR"/*.key  # só desenvolvimento: lidas por serviços com UIDs diferentes
chmod 600 "$DIR/ca.key"
chmod 755 "$DIR"
echo "PKI de desenvolvimento em $DIR (domínio de confiança ${DOMINIO})"
