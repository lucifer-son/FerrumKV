# Guia de Contribuição

Projeto acadêmico individual (UFRPE). Este guia registra o fluxo de trabalho para manter o histórico limpo e rastreável.

## Fluxo

1. Cada tarefa do [roadmap](ROADMAP.md) vira uma issue (modelo em `.github/ISSUE_TEMPLATE`).
2. Branch por tarefa: `fase-N/descricao-curta` (exemplo: `fase-1/eleicao-lider`).
3. Commits no padrão Conventional Commits: `feat(raft-core): ...`, `fix(lsm-storage): ...`, `docs(adr): ...`, `test(chaos): ...`.
4. Antes de abrir PR ou fazer merge, rodar `cargo fmt --all -- --check`, `cargo clippy --workspace -- -D warnings` e `cargo test --workspace`.
5. Decisões de arquitetura novas ou alteradas viram um ADR em `docs/adr/` no mesmo PR.

## Regras do núcleo

- `raft-core` não pode depender de rede, disco, threads nem relógio do sistema.
- Toda regra de segurança do Raft (Figura 2 do artigo) deve ter ao menos um teste nomeado após ela.
