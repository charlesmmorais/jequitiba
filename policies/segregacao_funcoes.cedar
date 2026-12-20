// Segregação de funções (RF-ORG-06), defesa em profundidade além da validação na criação
// da RoleAssignment: nenhuma ação quando a pessoa acumula papéis declarados conflitantes.
@id("segregacao_funcoes")
forbid (principal, action, resource)
when { principal.hasConflictingRoles };
