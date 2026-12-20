# Selo PKCS#11 pelo plugin externo kms-pkcs11 (ADR 0028; D-1, V-27). No make dev o
# HSM é o SoftHSM v2; nos perfis reais, a biblioteca PKCS#11 do HSM do órgão.
# O PIN vem de BAO_HSM_PIN (sintético no make dev).
plugin_directory = "/openbao/plugins"

plugin "kms" "pkcs11" {
  command   = "openbao-plugin-kms-pkcs11"
  version   = "v0.4.0"
  sha256sum = "9dfa8d6798826bad1a4d86f5dada8a6b5b5d76a1116f3c5cae596a6f7e79e021"
}

seal "pkcs11" {
  lib         = "/opt/softhsm/lib/softhsm/libsofthsm2.so"
  token_label = "OpenBao"
  key_label   = "bao-root-key-aes"
  # AES-256-GCM: primeiro mecanismo da documentação do OpenBao e o mesmo AEAD da
  # lista fechada do crate crypto (ADR 0044).
  mechanism   = "AES_GCM"
}
