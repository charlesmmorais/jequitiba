// Leitura por compartilhamento entre órgãos: só não classificados, só quem está no grant
// (pessoa, equipe, unidade ou órgão) (seção 11; ADR 0032).
// Lista do que pode passar, não do que não pode (P-44): nível desconhecido não passa.
@id("leitura_compartilhamento")
permit (principal, action == Action::"document.read", resource)
when {
  resource.tenant != principal.tenant &&
  resource.classificationGrade == "unclassified" &&
  ["public", "restricted"].contains(resource.accessLevel) &&
  principal in resource.case.activeGrantees
};
