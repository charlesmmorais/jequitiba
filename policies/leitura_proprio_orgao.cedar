// Leitura de documento no próprio órgão: público, participante, restrito na unidade ou
// credencial explícita (seção 11).
@id("leitura_proprio_orgao")
permit (principal, action == Action::"document.read", resource)
when {
  resource.tenant == principal.tenant &&
  (
    (resource.accessLevel == "public" && resource.classificationGrade == "unclassified") ||
    (resource.accessLevel == "restricted" && resource.classificationGrade == "unclassified" &&
      (principal in resource.case.participants || principal.units.contains(resource.case.ownerUnit))) ||
    (resource.accessLevel == "confidential" && principal in resource.case.explicitCredentials) ||
    (resource.classificationGrade == "reserved" && principal in resource.case.explicitCredentials)
  )
};
