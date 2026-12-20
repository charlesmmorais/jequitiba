# Comandos do Jequitibá (documento de visão, seção 15; F02 do M0).
PYTHON ?= python3

.PHONY: check dev

## Verificação rápida: a mesma da pipeline e do gancho de encerramento do agente.
check:
	$(PYTHON) scripts/check.py

## Ambiente local completo (perfil compose). Chega na F04.
dev:
	@echo "make dev ainda não existe: chega na F04 do M0 (perfil compose)." >&2
	@exit 1
