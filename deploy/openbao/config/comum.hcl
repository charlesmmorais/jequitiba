# Configuração comum do OpenBao no perfil compose (F04 do M0; ADRs 0028 e 0044).
ui            = false
disable_mlock = true

storage "raft" {
  path    = "/openbao/data"
  node_id = "openbao-1"
}

# TLS 1.3 só com troca de chaves híbrida, sem fallback clássico (ADR 0044, V-39).
listener "tcp" {
  address                      = "0.0.0.0:8200"
  # Um nó só no compose: a porta de cluster fica em localhost (fora da rede).
  cluster_address              = "127.0.0.1:8201"
  tls_cert_file                = "/pki/openbao.crt"
  tls_key_file                 = "/pki/openbao.key"
  tls_min_version              = "tls13"
  tls_key_exchange_preferences = ["X25519MLKEM768"]
}

api_addr     = "https://openbao.jequitiba.internal:8200"
cluster_addr = "https://127.0.0.1:8201"
