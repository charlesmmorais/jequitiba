#!/usr/bin/env bash
# Testes de fumaça do perfil compose (F04 do M0). Rodam com o `make dev` no ar.
# - Item 11 da suíte de conformidade, desde a F04 (ADR 0044; risco R11): em toda porta
#   interna, cliente só híbrido negocia X25519MLKEM768 e cliente só clássico é recusado,
#   salvo exceção registrada. A exceção do PostgreSQL (Keycloak com JDK 21, até
#   31/03/2027 — ADR 0045, V-48) vale para a porta inteira, porque ssl_groups é do
#   servidor; os demais clientes do banco forçam o híbrido do lado deles (F05/F06).
# - mTLS: Keycloak, S3, OTLP e Valkey não atendem cliente sem certificado.
# - CT-10 e superfície: em cada namespace de rede, nada escuta fora de 127.0.0.1
#   além da porta prevista do serviço.
# - Borda: token do realm sintético com o claim tenant_id (S-1); X-Forwarded-Host do
#   cliente não muda o emissor anunciado.
set -euo pipefail
RAIZ="$(cd "$(dirname "$0")/../../.." && pwd)"
PKI="$RAIZ/deploy/compose/.pki"
CLIENTE_OPENSSL="postgres:18.7"            # OpenSSL 3.5.10
CLIENTE_CURL="jequitiba/openbao:dev"       # curl com OpenSSL 3.5.10
falhas=0
ok() { echo "ok: $*"; }
falha() { echo "FALHOU: $*"; falhas=$((falhas + 1)); }

ssl() {  # ssl <grupos> <host:porta> [args extras do s_client]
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
    ok "$nome negocia X25519MLKEM768"
  else
    falha "$nome sem X25519MLKEM768: $(tail -3 <<<"$saida" | tr '\n' ' ')"
  fi
  saida="$(ssl X25519:prime256v1 "$alvo" "$@" || true)"
  if conectou "$saida"; then
    if [[ "$classico" == "sim" ]]; then ok "$nome aceita cliente clássico ($(grupo "$saida")), exceção registrada até 31/03/2027"
    else falha "$nome aceitou cliente só clássico ($(grupo "$saida"))"; fi
  else
    if [[ "$classico" == "sim" ]]; then falha "$nome recusou cliente clássico, mas a exceção do Keycloak depende dele"
    else ok "$nome recusa cliente só clássico"; fi
  fi
}

# responde <host:porta> <pedido> <trecho esperado> [args extras]: aplicação respondeu?
responde() {
  local alvo="$1" pedido="$2" trecho="$3"; shift 3
  local saida  # capturada antes do grep: com pipefail, grep -q + SIGPIPE daria falso negativo
  saida="$(docker run --rm --network jequitiba -v "$PKI:/pki:ro" "$CLIENTE_OPENSSL" sh -c \
    "(printf '$pedido'; sleep 2) | timeout 10 openssl s_client -quiet -connect $alvo -tls1_3 -groups X25519MLKEM768 -CAfile /pki/ca.crt $* 2>/dev/null" || true)"
  grep -q "$trecho" <<<"$saida"
}

par() { echo "-cert /pki/$1.crt -key /pki/$1.key"; }

checar "borda (Envoy)"            envoy.jequitiba.internal:8443          nao
checar "Keycloak (Envoy ao lado)" keycloak.jequitiba.internal:8443       nao "$(par envoy)"
checar "OpenBao"                  openbao.jequitiba.internal:8200        nao
checar "SeaweedFS S3 (Envoy)"     seaweedfs.jequitiba.internal:8333      nao "$(par core)"
checar "Valkey"                   valkey.jequitiba.internal:6379         nao "$(par core)"
checar "OTel OTLP gRPC"           otel-collector.jequitiba.internal:4317 nao "$(par core)"
checar "OTel OTLP HTTP"           otel-collector.jequitiba.internal:4318 nao "$(par core)"
checar "PostgreSQL"               postgres.jequitiba.internal:5432       sim "-starttls postgres"

# mTLS: com o certificado certo a aplicação responde; sem certificado, não.
HTTP='GET / HTTP/1.0\r\nHost: x\r\n\r\n'
mtls() {  # mtls <nome> <alvo> <pedido> <trecho> <par permitido> [par recusado]
  local nome="$1" alvo="$2" pedido="$3" trecho="$4" bom="$5" ruim="${6:-}"
  if responde "$alvo" "$pedido" "$trecho" "$(par "$bom")"; then ok "$nome atende $bom com certificado"
  else falha "$nome não atendeu $bom com certificado"; fi
  if responde "$alvo" "$pedido" "$trecho"; then falha "$nome atendeu cliente sem certificado"
  else ok "$nome não atende cliente sem certificado"; fi
  if [[ -n "$ruim" ]]; then
    if responde "$alvo" "$pedido" "$trecho" "$(par "$ruim")"; then falha "$nome atendeu a identidade $ruim, fora da lista"
    else ok "$nome recusa a identidade $ruim (SAN fora da lista)"; fi
  fi
}
mtls "Keycloak (Envoy ao lado)" keycloak.jequitiba.internal:8443 "$HTTP" "HTTP/" envoy core
mtls "SeaweedFS S3 (Envoy)"     seaweedfs.jequitiba.internal:8333 "$HTTP" "HTTP/" core envoy
mtls "OTel OTLP HTTP"           otel-collector.jequitiba.internal:4318 "$HTTP" "HTTP/" core
mtls "Valkey"                   valkey.jequitiba.internal:6379 'PING\r\n' "PONG" core

# CT-10 e superfície: portas em escuta fora do loopback, por namespace de rede.
escuta_externa() {  # escuta_externa <contêiner> → portas TCP em LISTEN fora do loopback
  docker run --rm --network "container:$1" "$CLIENTE_OPENSSL" sh -c "cat /proc/net/tcp; cat /proc/net/tcp6 2>/dev/null; true" | python3 -c '
import sys
portas = set()
for l in sys.stdin:
    c = l.split()
    if len(c) < 4 or c[3] != "0A":
        continue
    ip, porta = c[1].split(":")
    # loopback: 127.0.0.0/8 (inclui o DNS embutido do Docker, 127.0.0.11), ::1 e o
    # IPv4 mapeado em IPv6 (::ffff:127.x.x.x), como a JVM escuta quando há IPv6.
    if len(ip) == 8 and ip.endswith("7F"):
        continue
    if ip == "00000000000000000000000001000000":
        continue
    if len(ip) == 32 and ip.startswith("0000000000000000FFFF0000") and ip.endswith("7F"):
        continue
    portas.add(int(porta, 16))
    print(f"  escuta: {ip}:{int(porta, 16)}", file=sys.stderr)
print(" ".join(str(p) for p in sorted(portas)))'
}
for alvo in "seaweedfs:8333" "keycloak:8443" "openbao:8200" "postgres:5432" "valkey:6379" \
            "otel-collector:4317 4318" "envoy:8443"; do
  servico="${alvo%%:*}"; previstas="${alvo#*:}"
  obtidas="$(escuta_externa "jequitiba-$servico-1")"
  if [[ "$obtidas" == "$previstas" ]]; then ok "$servico só escuta fora do loopback em: $previstas"
  else falha "$servico escuta fora do loopback em: $obtidas (previsto: $previstas)"; fi
done

# Borda: token com tenant_id de cada órgão sintético; X-Forwarded-Host não muda o emissor.
IP_BORDA="$(docker inspect -f '{{(index .NetworkSettings.Networks "jequitiba").IPAddress}}' jequitiba-envoy-1)"
borda() {
  docker run --rm --network jequitiba -v "$PKI/ca.crt:/pki/ca.crt:ro" --entrypoint curl "$CLIENTE_CURL" \
    -sS --cacert /pki/ca.crt --curves X25519MLKEM768 --tlsv1.3 --resolve "localhost:8443:$IP_BORDA" "$@"
}
for trio in "ana.ficticia:senha-dev-ana:01940000-0000-7000-8000-00000000000a" \
            "bruno.ficticio:senha-dev-bruno:01940000-0000-7000-8000-00000000000b"; do
  IFS=: read -r usuario senha tenant <<<"$trio"
  resposta="$(borda -d grant_type=password -d client_id=jequitiba-teste-dev -d "username=$usuario" \
    -d "password=$senha" -d scope=openid https://localhost:8443/realms/jequitiba/protocol/openid-connect/token)"
  obtido="$(python3 -c '
import base64, json, sys
tok = json.loads(sys.argv[1])["access_token"].split(".")[1]
print(json.loads(base64.urlsafe_b64decode(tok + "=" * (-len(tok) % 4)))["tenant_id"])' "$resposta" 2>/dev/null || echo "sem token: ${resposta:0:200}")"
  if [[ "$obtido" == "$tenant" ]]; then ok "token de $usuario com tenant_id $tenant"
  else falha "token de $usuario: $obtido"; fi
done
emissor="$(borda -H 'X-Forwarded-Host: atacante.invalid' -H 'X-Forwarded-For: 203.0.113.9' \
  https://localhost:8443/realms/jequitiba/.well-known/openid-configuration | python3 -c 'import json,sys; print(json.load(sys.stdin)["issuer"])' 2>/dev/null || echo erro)"
if [[ "$emissor" == "https://localhost:8443/realms/jequitiba" ]]; then ok "X-Forwarded-Host forjado não muda o emissor ($emissor)"
else falha "emissor anunciado: $emissor"; fi

if [[ $falhas -gt 0 ]]; then echo "REPROVADO: $falhas falha(s)"; exit 1; fi
echo "PASSOU: fumaça do perfil compose"
