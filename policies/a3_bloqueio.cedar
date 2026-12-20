// Bloqueio estrutural A3: nenhuma ação de efeito jurídico, de permissão ou de aprovação
// via IA, MCP ou extensão (seção 11; regra inviolável). `ai_proposal.approve` garante que a
// IA nunca aprova a própria proposta (invariante 8).
// Lista dos canais permitidos, só humanos (ui, mobile), como na seção 11 (motor
// declarativo, item 2) e no ADR 0049; o trecho Cedar da seção 11 lista só os proibidos
// e deixaria `api` e canais futuros passarem (P-45).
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
when { !["ui", "mobile"].contains(context.actingVia) };
