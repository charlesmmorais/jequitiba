#!/usr/bin/env bash
# Testes de fumaça do perfil compose (F04 do M0). Rodam com o `make dev` no ar.
# - Item 11 da suíte de conformidade, desde a F04 (ADR 0044; risco R11): em toda
#   porta interna, cliente só híbrido conecta e negocia X25519MLKEM768; cliente só
#   clássico é recusado, salvo exceção registrada (PostgreSQL, por causa do
#   Keycloak com JDK 21, até 31/03/2027 — ADR 0045, V-48).
# - CT-10: o filer e as portas internas do SeaweedFS são inalcançáveis na rede.
# - Token do realm sintético com o claim tenant_id (S-1).
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
PKI="$RAIZ/deploy/compose/.pki"
CLIENTE_OPENSSL="postgres:18.7"            # OpenSSL 3.5.10
CLIENTE_CURL="jequitiba/openbao:dev"       # curl com OpenSSL 3.5.10
falhas=0

ssl() {  # ssl <grupos> <host:porta> [args extras]
  local grupos="$1" alvo="$2"; shift 2
  docker run --rm --network jequitiba -v "$PKI:/pki:ro" "$CLIENTE_OPENSSL" \
    sh -c "echo | timeout 15 openssl s_client -connect $alvo -tls1_3 -groups $grupos -CAfile /pki/ca.crt -verify_return_error -brief $* 2>&1"
}

# Conexão TLS 1.3 estabelecida? (o -brief imprime a versão só quando o handshake fecha)
conectou() { grep -q "^Protocol version: TLSv1.3" <<<"$1"; }
# Grupo negociado: híbrido sai em "Negotiated TLS1.3 group"; clássico, em "Peer Temp Key".
grupo() { sed -n 's/^Negotiated TLS1.3 group: //p; s/^Peer Temp Key: \([^,]*\).*/\1/p' <<<"$1" | head -1; }

checar() {  # checar <nome> <host:porta> <aceita_classico: sim|nao> [args extras]
  local nome="$1" alvo="$2" classico="$3"; shift 3
  local saida
  saida="$(ssl X25519MLKEM768 "$alvo" "$@" || true)"
  if conectou "$saida" && [[ "$(grupo "$saida")" == "X25519MLKEM768" ]]; then
    echo "ok: $nome negocia X25519MLKEM768"
  else
    echo "FALHOU: $nome sem X25519MLKEM768:"; sed 's/^/    /' <<<"$saida" | tail -5; falhas=$((falhas + 1))
  fi
  saida="$(ssl X25519:prime256v1 "$alvo" "$@" || true)"
  if conectou "$saida"; then
    if [[ "$classico" == "sim" ]]; then
      echo "ok: $nome aceita cliente clássico ($(grupo "$saida")), exceção registrada até 31/03/2027"
    else
      echo "FALHOU: $nome aceitou cliente só clássico ($(grupo "$saida"))"; falhas=$((falhas + 1))
    fi
  else
    if [[ "$classico" == "sim" ]]; then
      echo "FALHOU: $nome recusou cliente clássico, mas a exceção do Keycloak depende dele"; falhas=$((falhas + 1))
    else
      echo "ok: $nome recusa cliente só clássico"
    fi
  fi
}

MTLS="-cert /pki/core.crt -key /pki/core.key"
checar "borda (Envoy)"            envoy.jequitiba.internal:8443          nao
checar "Keycloak (Envoy ao lado)" keycloak.jequitiba.internal:8443       nao
checar "OpenBao"                  openbao.jequitiba.internal:8200        nao
checar "SeaweedFS S3 (Envoy)"     seaweedfs.jequitiba.internal:8333      nao
checar "Valkey (mTLS)"            valkey.jequitiba.internal:6379         nao "$MTLS"
checar "OTel OTLP gRPC"           otel-collector.jequitiba.internal:4317 nao
checar "OTel OTLP HTTP"           otel-collector.jequitiba.internal:4318 nao
checar "PostgreSQL"               postgres.jequitiba.internal:5432       sim "-starttls postgres"

# CT-10: portas internas do SeaweedFS inalcançáveis a partir de outro contêiner.
for porta in 8888 9333 8080 8334 18888 19333; do
  if docker run --rm --network jequitiba "$CLIENTE_OPENSSL" \
       bash -c "timeout 3 bash -c '</dev/tcp/seaweedfs.jequitiba.internal/$porta'" 2>/dev/null; then
    echo "FALHOU: porta $porta do SeaweedFS alcançável na rede"; falhas=$((falhas + 1))
  else
    echo "ok: porta $porta do SeaweedFS inalcançável (CT-10)"
  fi
done

# Valkey exige certificado de cliente.
saida="$(ssl X25519MLKEM768 valkey.jequitiba.internal:6379 || true)"
if ! conectou "$saida"; then
  echo "ok: Valkey recusa cliente sem certificado"
else
  docker run --rm --network jequitiba -v "$PKI:/pki:ro" "$CLIENTE_OPENSSL" sh -c \
    "printf 'PING\r\n' | timeout 5 openssl s_client -quiet -connect valkey.jequitiba.internal:6379 -tls1_3 -groups X25519MLKEM768 -CAfile /pki/ca.crt 2>/dev/null" | grep -q PONG \
    && { echo "FALHOU: Valkey respondeu sem certificado de cliente"; falhas=$((falhas + 1)); } \
    || echo "ok: Valkey não atende cliente sem certificado"
fi

# Token pela borda, com o claim tenant_id de cada órgão sintético.
for par in "ana.ficticia:senha-dev-ana:01940000-0000-7000-8000-00000000000a" \
           "bruno.ficticio:senha-dev-bruno:01940000-0000-7000-8000-00000000000b"; do
  IFS=: read -r usuario senha tenant <<<"$par"
  resposta="$(docker run --rm --network jequitiba -v "$PKI:/pki:ro" --entrypoint curl "$CLIENTE_CURL" \
    -sS --cacert /pki/ca.crt --curves X25519MLKEM768 --tlsv1.3 \
    --resolve localhost:8443:"$(docker inspect -f '{{(index .NetworkSettings.Networks "jequitiba").IPAddress}}' jequitiba-envoy-1)" \
    -d grant_type=password -d client_id=jequitiba-teste-dev -d "username=$usuario" -d "password=$senha" -d scope=openid \
    https://localhost:8443/realms/jequitiba/protocol/openid-connect/token)"
  obtido="$(python3 -c '
import base64, json, sys
tok = json.loads(sys.argv[1])["access_token"].split(".")[1]
print(json.loads(base64.urlsafe_b64decode(tok + "=" * (-len(tok) % 4)))["tenant_id"])' "$resposta" 2>/dev/null || echo "sem token: ${resposta:0:200}")"
  if [[ "$obtido" == "$tenant" ]]; then
    echo "ok: token de $usuario com tenant_id $tenant"
  else
    echo "FALHOU: token de $usuario: $obtido"; falhas=$((falhas + 1))
  fi
done

if [[ $falhas -gt 0 ]]; then echo "REPROVADO: $falhas falha(s)"; exit 1; fi
echo "PASSOU: fumaça do perfil compose"
