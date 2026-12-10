# ADR-0009: Monorepo com Cargo workspace

- **Estado:** Aceita
- **Data:** 2026-12-10

## Decisão
Um único repositório com workspace Cargo contendo `raft-core`, `lsm-storage`, `kv-server` e `kv-cli`. Dependências fluem de fora para dentro: `kv-server` depende dos demais; `raft-core` não depende de nenhum crate do projeto.

## Consequências
Versionamento e CI simples; limites entre módulos impostos pelo compilador.
