# ADR 0023 · Portabilidade por portas e adaptadores

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0024 e 0026.

## Contexto

Na tabela da seção 10, a coluna "Por quê" desta linha detalha a própria decisão; o detalhe foi reproduzido na decisão abaixo, sem mudança.

## Decisão

Portabilidade por portas e adaptadores: O núcleo (`core`, `workers`, `ai-gateway`, `mcp`) fala apenas protocolos e portas abertas (PostgreSQL, porta `ObjectStore`, PKCS#11, HTTP compatível com OpenAI). Peculiaridades de provedores entram apenas em adaptadores isolados na camada de infraestrutura, cada um coberto pela suíte de conformidade

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0023 na seção 10 e as seções que a citam.

## Alternativas descartadas

Importar SDKs proprietários de AWS/Azure/GCP diretamente nos serviços de domínio; supor que todo armazenamento “compatível com S3” implementa Object Lock
