# Jequitibá

Fonte normativa: `docs/visao-arquitetura.md`, o Apêndice A em `docs/migracao.md` e o Apêndice B em `docs/conformidade/` (e-ARQ Brasil v2).
Leia a seção 1 do documento antes de qualquer tarefa. Onde algo divergir, vale o documento.

## Regras invioláveis
- Isolamento entre órgãos: toda consulta com contexto de tenant; RLS em toda tabela de negócio; usuário da aplicação nunca com BYPASSRLS.
- Nenhuma ação A3 (assinar, dar ciência, eliminar, mudar permissão ou sigilo, aprovar proposta) com `acting_via` igual a `ai`, `mcp` ou `extension`.
- Decisão técnica só muda por ADR em `docs/adr/`.
- Versão, recurso ou limite de terceiros só com fonte oficial registrada em `docs/verificacao.md` (seção 18).
- Dúvida não especificada: registre em `docs/perguntas.md` e siga a opção mais conservadora.
- Nunca faça commit na `main`: um pull request por fatia vertical, citando os RFs.
- Mensagens de commit sem a linha "Claude-Session: ...".

## Estrutura atual
- `docs/` — documento de visão e arquitetura e Apêndice A (migração).
- `pacotes/exemplos/` — pacotes de referência no formato `jequitiba.pacote/v1`.
- `sdk/esquema/` — esquema do manifesto e validador de pacotes:
  `python sdk/esquema/validar_pacote.py pacotes/exemplos/<pacote> sdk/esquema/pacote.schema.json`
