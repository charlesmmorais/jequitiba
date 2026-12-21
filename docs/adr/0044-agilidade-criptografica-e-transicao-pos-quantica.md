# ADR 0044 · Agilidade criptográfica e transição pós-quântica

- **Status:** aceito pelo revisor humano em 19/12/2026, com a revisão v0.9.4 do documento de visão (`docs/propostas/v0.9.4.md`).
- **Altera:** ADR 0042, item 2: o campo único `sig_alg` das raízes de Merkle passa a ser a lista `signatures`. ADR 0026: acrescenta o item 11 à suíte de conformidade.
- **Relacionados:** ADR 0005 (`signer`), ADR 0028 (cofre selado pelo HSM), ADR 0029 (auditoria), ADR 0040 (SPIFFE), ADR 0045 (Envoy ao lado do Keycloak); RNF-10, RNF-28; verificações V-36 a V-45.

## Contexto

- A IN ITI nº 35/2026 incluiu ML-DSA e ML-KEM no DOC-ICP-01.01 (versão 6.0), e a IN nº 39/2026 aprovou o DOC-ICP-01.01 vigente (V-44). O ITI prevê a migração das infraestruturas da ICP-Brasil a partir de 2028.
- A estratégia da Abin/Cepesc (orientação, não norma) marca 2029 para o início da migração de sistemas críticos e 2035 para a conclusão (V-43).
- O Jequitibá guarda documentos por décadas. O tráfego gravado hoje com troca de chaves clássica pode ser decifrado no futuro.
- O ecossistema do M0 já negocia `X25519MLKEM768` por padrão em vários pontos: Envoy 1.40, rustls com aws-lc-rs, Go 1.24+ (OpenBao, SeaweedFS) e OpenSSL 3.5 (Valkey, imagem do PostgreSQL). O PostgreSQL 18 precisa de configuração, e o Keycloak só tem o híbrido com JDK 25.0.5 ou mais novo (V-36 a V-41).

## Decisão

1. **Nenhum algoritmo fixo no código.** Todo dado assinado, cifrado ou com hash grava o identificador do algoritmo. Os algoritmos aceitos vêm de uma **lista fechada no crate `crypto`**, que é a porta única para primitivas criptográficas. Usar primitiva criptográfica fora dele falha o build (teste de arquitetura).
2. **Transporte:** todo TLS negocia `X25519MLKEM768` desde o M0. Nas conexões internas não há *fallback* clássico: um cliente que só oferece grupos clássicos é recusado. Exceções só por lista versionada e aprovada, com prazo de remoção. Na borda pública, o *fallback* clássico é permitido no portal do cidadão e no verificador público, com métrica por órgão (P-23). Na API de órgãos e nas conexões internas não é permitido.
3. **Assinaturas próprias da plataforma** (raízes de Merkle, atestados de migração, pacotes do catálogo, comandos da frota): híbridas, com uma assinatura clássica e uma ML-DSA-65, ambas com chave no cofre selado pelo HSM.
   - As raízes guardam a lista `signatures`, em que cada item tem `alg`, `key_id` e `value`.
   - **Uma raiz só é válida se todas as assinaturas da lista forem válidas.**
   - Um `alg` fora da lista fechada do crate `crypto` torna a raiz inválida.
   - No M0, a lista fica vazia: o carimbo do tempo chega no M4 (P-13) e a assinatura híbrida, no M1.
4. **Hash da trilha:** continua SHA-256 com `hash_alg` em cada registro (ADR 0042). Uma eventual troca para SHA-384 é reavaliada no M12 (P-24).
5. **Assinaturas ICP-Brasil:** o `signer` segue o DOC-ICP-01.01 vigente. ML-DSA só é ativado quando houver certificados ICP-Brasil ML-DSA. Documentos assinados com algoritmo clássico recebem renovação periódica do carimbo do tempo de arquivo (PAdES-LTA), com carimbo pós-quântico assim que houver ACT credenciada que o emita.
6. **Inventário:** a esteira gera um CBOM (CycloneDX) por imagem e falha se surgir algoritmo fora de `security/crypto-allowlist.yaml`.
7. **HSM:** aquisição ou renovação de HSM pelo órgão exige suporte a ML-DSA e ML-KEM. HSM legado é aceito com prazo de troca registrado no aceite do perfil.
8. **Suíte de conformidade, item 11:** toda porta interna recusa cliente sem troca híbrida, salvo exceção registrada; a borda pública registra a proporção de conexões híbridas.

## Consequências

- No M0: crate `crypto` (F02); configuração híbrida do PostgreSQL, do OpenBao e do Valkey (F04); `core` só com o provedor aws-lc-rs (F06); lista `signatures` nas raízes (F09); CBOM (F11); item 11 e critério C10 (F12).
- O aws-lc-rs compila código C, o que pode exigir ferramentas extras no build (verificar na F02).
- Clientes antigos sem suporte ao híbrido perdem acesso às portas internas. Na borda pública continuam funcionando, com registro.
- Certificados de autenticação TLS seguem clássicos até haver ML-DSA no ecossistema da web PKI (V-36).

## Alternativas descartadas

- Esperar norma com prazo do governo: o tráfego gravado hoje fica exposto, e a troca posterior exigiria migrar dados.
- Adotar só ML-KEM puro agora: implementações ainda novas; o híbrido protege se um dos dois falhar.
- Campo único `sig_alg` nas raízes: não comporta a assinatura híbrida.

## Adendo 1 de 21/12/2026 · Verificação dos tokens do Keycloak (RS256)

- **Status:** em vigor desde o merge do pull request da F06b, parte 2. Fecha a P-49.

### Contexto

O `core` valida os JWT do Keycloak diretamente pelo JWKS (ADR 0001; F06b). A lista fechada do crate `crypto` não tinha algoritmo de assinatura de token. O Keycloak assina com RS256 por padrão. Não há JWS pós-quântico padronizado que o Keycloak emita.

### Decisão

1. **RS256** (RSASSA-PKCS1-v1_5 com SHA-256, módulo de 2048 a 8192 bits) entra na lista fechada com finalidade própria, `TokenSignature`, **só para verificação**. A plataforma não assina tokens.
2. Qualquer outro `alg`, inclusive `none`, `HS256`, `PS256` e `ES256`, é recusado antes da verificação. Cabeçalho com `crit` também é recusado.
3. RS256 entra em `security/crypto-allowlist.yaml` quando o CBOM chegar (F11).
4. **Revisão:** trocar para PS256 ou ES256, ou para um JWS pós-quântico quando o Keycloak oferecer, exige trocar a chave do realm e a lista, por novo adendo.

### Consequências

- O token não é dado guardado: a recusa grava só o motivo no `access_log` (ADR 0043), sem o token.
- O risco quântico de RS256 afeta só a autenticação no momento do uso (o token vence em minutos), não a confidencialidade de dados guardados, que o item 2 protege com o TLS híbrido.
