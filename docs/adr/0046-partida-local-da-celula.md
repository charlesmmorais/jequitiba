# ADR 0046 · Partida local da célula como cliente da API administrativa

- **Status:** aceito pelo revisor humano em 19/12/2026, com a revisão v0.9.5 (`docs/propostas/v0.9.5.md`).
- **Relacionados:** ADR 0033 (plano de controle), ADR 0028 (cofre selado pelo HSM), ADR 0040 (SPIFFE por perfil); RF-PLT-04, RF-PLT-06, RF-PLT-08; seção 9 (perfis).

## Contexto

Pelo ADR 0033, quem cria órgãos, com estrutura, chaves e cotas, é o plano de controle, que entra no M10 (célula do piloto) e no M12 (frota). Instalações próprias (`compose`, `k8s-onprem`) e ambientes desconectados precisam dar a partida antes disso, e algumas nunca terão plano de controle. Sem um caminho definido, a primeira criação de órgão viraria um script ad hoc com acesso direto ao banco e ao cofre, fora da auditoria.

## Decisão

1. A célula expõe uma **API administrativa** única para criar órgão, primeiro administrador, KEK, coortes iniciais e cotas. Ela tem identidade SPIFFE própria, registra cada chamada no log de transparência e não tem caminho paralelo.
2. O comando `jequitiba init` (RF-PLT-08) e o plano de controle são **clientes dessa mesma API**.
3. O `init`:
   - recusa rodar sobre célula já iniciada e é idempotente nos passos que repete;
   - conduz a cerimônia de chaves do perfil: partes do selo Shamir com quórum no `compose`; selo PKCS#11 e KEK do órgão nos perfis com HSM;
   - nunca exporta chaves nem as partes do Shamir para fora da cerimônia.
4. Quando a célula passa a ser gerida por um plano de controle, ela se registra nele por conexão **iniciada pela célula**. Os órgãos criados pelo `init` são adotados sem recriação; o plano de controle continua sem acesso a conteúdo e a chaves.

## Consequências

- O M1 entrega a API administrativa mínima e o `init` para `compose` e `kind`. A custódia compartilhada da KEK (RF-PLT-06) entra no M5.
- O plano de controle do M10 não precisa de outro mecanismo de criação: ele chama a mesma API.
- A suíte de conformidade testa que a API administrativa não aceita chamada sem a identidade autorizada e que o `init` recusa célula já iniciada.

## Alternativas descartadas

- Script de partida com acesso direto ao banco e ao cofre: fora da auditoria e diferente do caminho do plano de controle.
- Exigir o plano de controle em toda instalação: inviável em ambiente desconectado e em instalação própria pequena.
