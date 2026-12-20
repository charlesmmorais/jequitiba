# Comandos do Jequitibá (documento de visão, seção 15; F02 do M0).
PYTHON ?= python3

COMPOSE := docker compose -f deploy/compose/compose.yaml
# CA extra opcional para builds atrás de proxy que reassina TLS (sessão de nuvem):
#   make dev CA_EXTRA=/caminho/ca.pem
CA_EXTRA ?=
virgula := ,

.PHONY: check dev dev-imagens dev-down dev-limpar dev-teste

## Verificação rápida: a mesma da pipeline e do gancho de encerramento do agente.
check:
	$(PYTHON) scripts/check.py

## Ambiente local completo (perfil compose; F04): PKI de desenvolvimento, imagem do
## OpenBao, serviços e inicialização do cofre na primeira vez.
dev: dev-imagens
	deploy/compose/pki/gerar-pki.sh
	$(COMPOSE) up -d --wait --wait-timeout 600
	deploy/compose/inicializar-cofre.sh

dev-imagens:
	DOCKER_BUILDKIT=1 docker build $(if $(CA_EXTRA),--secret id=ca_extra$(virgula)src=$(CA_EXTRA)) \
		-f deploy/openbao/Dockerfile -t jequitiba/openbao:dev .

## Testes de fumaça do perfil compose: TLS híbrido em toda porta interna (item 11),
## filer inalcançável (CT-10), token com tenant_id e testes de unseal do cofre.
dev-teste:
	deploy/compose/testes/fumaca.sh
	deploy/openbao/testes/unseal-pkcs11.sh
	deploy/openbao/testes/unseal-shamir.sh

## Para os serviços (mantém os volumes).
dev-down:
	$(COMPOSE) down

## Para os serviços e apaga volumes, PKI e segredos de desenvolvimento.
dev-limpar:
	$(COMPOSE) down -v
	rm -rf deploy/compose/.pki deploy/compose/.dev
