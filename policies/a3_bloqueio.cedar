// Bloqueio estrutural A3: nenhuma ação de efeito jurídico, de permissão ou de aprovação
// via IA, MCP ou extensão (seção 11; regra inviolável). `ai_proposal.approve` garante que a
// IA nunca aprova a própria proposta (invariante 8).
@id("a3_bloqueio")
forbid (principal, action in [
  Action::"signature.sign",
  Action::"summons.acknowledge",
  Action::"disposition.approve",
  Action::"disposition.execute",
  Action::"access_level.downgrade",
  Action::"security_classification.modify",
  Action::"permission.modify",
  Action::"ai_proposal.approve"
], resource)
when { ["mcp", "ai", "extension"].contains(context.actingVia) };
