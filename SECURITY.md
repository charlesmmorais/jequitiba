# Segurança

## Como relatar uma vulnerabilidade

**Não abra issue pública.** Use o relato privado de vulnerabilidades do GitHub:
aba **Security** deste repositório → **Report a vulnerability**.

Inclua, se puder:

- o componente e a versão (ou o commit);
- os passos para reproduzir;
- o impacto esperado (por exemplo: leitura entre órgãos, contorno do bloqueio de atos A3, vazamento de conteúdo em log);
- uma forma de contato para esclarecimentos.

Não inclua dados reais de pessoas ou de órgãos no relato. Use dados sintéticos.

## O que tratamos como mais grave

- Acesso a dado de um órgão a partir de outro sem `AccessGrant` (RNF-01).
- Ato com efeito jurídico (A3) executado por IA, MCP ou extensão.
- Falha que permita recuperar conteúdo depois da eliminação criptográfica.
- Exposição de chaves, segredos ou conteúdo de documento.

## Prazo

O projeto se compromete a abrir o pull request com a correção de vulnerabilidade crítica em até 72 horas a partir da divulgação (seção 15 do documento de visão, regra 7). O relato e a correção são divulgados depois que a versão corrigida estiver disponível.

## Escopo

Este repositório está em construção (marco M0). Ainda não há versão em produção.
