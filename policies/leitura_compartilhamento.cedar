// Leitura por compartilhamento entre órgãos: só não classificados, só quem está no grant
// (pessoa, equipe, unidade ou órgão) (seção 11; ADR 0032).
@id("leitura_compartilhamento")
permit (principal, action == Action::"document.read", resource)
when {
  resource.tenant != principal.tenant &&
  resource.classificationGrade == "unclassified" &&
  resource.accessLevel != "confidential" &&
  principal in resource.case.activeGrantees
};
