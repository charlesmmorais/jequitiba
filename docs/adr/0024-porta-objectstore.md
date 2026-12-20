# ADR 0024 · Porta ObjectStore com Ceph RGW, SeaweedFS e adaptadores nativos

- **Status:** aceito; decisão da seção 10 do documento de visão (versões 0.2 a 0.9.7), transcrita em arquivo na F03 do M0 em 20/12/2026, sem mudar a decisão (suposição S-3).
- **Relacionados:** ADRs 0023 e 0026 (item 8); V-28.

## Contexto

O MinIO removeu recursos administrativos da edição comunitária (2025), parou de publicar imagens e binários (outubro de 2025) e foi arquivado (12/02/2026). O Garage não suporta versionamento nem Object Lock. O SeaweedFS implementa Object Lock com modos *governance* e *compliance*. A API compatível com S3 do GCS não cobre Object Lock do S3, e o Azure Blob não fala S3: ambos exigem adaptador nativo

## Decisão

Objetos: porta `ObjectStore` com Ceph RGW (on-prem e `saas-cells`), SeaweedFS (dev e `compose`) e adaptadores nativos para S3, GCS e Azure Blob; MinIO e Garage descartados

## Consequências

- A decisão vale para todo o código e toda implantação; mudá-la exige novo ADR (seção 1, item 4).
- Onde ela aparece no documento de visão: a linha do ADR 0024 na seção 10 e as seções que a citam.
- Ressalva verificada no planejamento do M0 (D-2, V-28): no SeaweedFS, a exclusão de versão sob retenção COMPLIANCE pela API S3 é recusada segundo o mantenedor, mas o **filer** é outro componente e não aplica Object Lock. No perfil `compose`, o filer fica sem porta publicada; o teste de contrato da porta `ObjectStore` (F08 do M0, CT-01 a CT-11) decide se o SeaweedFS 4.58 se mantém.

## Alternativas descartadas

Manter MinIO; usar Garage; usar uma API S3 única para todas as nuvens
