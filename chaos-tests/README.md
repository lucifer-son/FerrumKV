# chaos-tests

Scripts de injeção de falhas e cargas de trabalho para os experimentos.

- `scripts/`: partição de rede (iptables), atraso e perda (tc/netem), SIGKILL do líder.
- `workloads/`: geradores de carga e registro de históricos de operações para o checker de linearizabilidade.
- Plano completo: [docs/experimentos/plano-de-experimentos.md](../docs/experimentos/plano-de-experimentos.md).
