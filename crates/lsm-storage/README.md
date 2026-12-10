# lsm-storage

Motor de armazenamento próprio baseado em LSM-Tree: WAL com CRC32, MemTable ordenada e SSTables imutáveis.

- **Decisões:** [ADR-0006](../../docs/adr/0006-lsm-tree-proprio.md) e [ADR-0011](../../docs/adr/0011-log-raft-e-wal-separados.md).
- **Fase de implementação:** 3 (motor) e 4 (persistência do estado Raft).
