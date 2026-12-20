# ADR 0028 · Cofre selado pelo HSM do órgão, sem KMS do provedor

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADR 0014; V-27; P-11.

## Contexto

Se o KMS do provedor abre o cofre, a chave que protege todas as outras fica com o provedor e a promessa de controle do órgão deixa de valer. A retenção curta dos snapshots limita a janela em que uma chave de coorte destruída ainda pode ser restaurada

## Decisão

Cofre selado pelo HSM do órgão ou do operador nacional (selo PKCS#11 do OpenBao); KMS de provedor de nuvem não participa da cadeia de chaves; snapshots do cofre com retenção máxima de 35 dias

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0028 na seção 10 e as seções que a citam.
- Fato verificado no planejamento do M0 (D-1, V-27; P-11): no OpenBao 2.7 o selo PKCS#11 deixou de ser embutido e passou a ser o plugin externo `openbao-plugin-kms-pkcs11`. A decisão não muda; o plugin e a biblioteca PKCS#11 ficam dentro da imagem, com SHA-256 fixado no repositório e conferido no build e na inicialização.

## Alternativas descartadas

Auto-unseal pelo KMS da nuvem; snapshots do cofre sem prazo
