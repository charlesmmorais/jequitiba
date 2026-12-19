#!/bin/sh
# Executa um script Python dos ganchos com o primeiro interpretador 3.10+ disponível.
# No Windows, "python3" pode ser o atalho da Microsoft Store, que não executa nada;
# por isso cada candidato é testado antes de ser usado.
# Sem interpretador, falha fechado (código 2): o gancho bloqueia em vez de ser ignorado.
for c in python3 python; do
  if command -v "$c" >/dev/null 2>&1 \
    && "$c" -c 'import sys; sys.exit(0 if sys.version_info >= (3, 10) else 1)' >/dev/null 2>&1; then
    exec "$c" "$@"
  fi
done
echo "Ganchos do agente: Python 3.10 ou mais novo não encontrado." >&2
exit 2
