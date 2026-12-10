# Registros de Decisões de Arquitetura (ADRs)

Formato: [MADR simplificado](0000-modelo.md). Estados: **Proposta**, **Aceita**, **Substituída**.

| ADR | Título | Estado |
| :--- | :--- | :--- |
| [0001](0001-rust-como-linguagem.md) | Rust como linguagem principal | Aceita |
| [0002](0002-raft-do-zero.md) | Raft implementado do zero, sem biblioteca de consenso | Aceita |
| [0003](0003-nucleo-deterministico-hexagonal.md) | Núcleo determinístico com arquitetura hexagonal | Aceita |
| [0004](0004-grpc-protobuf.md) | gRPC (Tonic) e Protobuf como contrato; gateway HTTP opcional | Aceita |
| [0005](0005-mtls-e-rbac.md) | mTLS com Rustls e RBAC por identidade do certificado | Proposta |
| [0006](0006-lsm-tree-proprio.md) | Motor LSM-Tree próprio (WAL, MemTable, SSTable) | Aceita |
| [0007](0007-leituras-readindex.md) | Leituras linearizáveis via ReadIndex | Aceita |
| [0008](0008-estrategia-de-testes.md) | Simulação determinística, caos e checker de linearizabilidade | Aceita |
| [0009](0009-monorepo-workspace.md) | Monorepo com Cargo workspace | Aceita |
| [0010](0010-ambiente-wsl2-docker.md) | Ambiente de desenvolvimento: WSL2 e Docker | Aceita |
| [0011](0011-log-raft-e-wal-separados.md) | Log do Raft separado do WAL/LSM do KV | Proposta |
| [0012](0012-console-web-opcional.md) | Console web como extra opcional | Proposta |
| [0013](0013-cluster-estatico.md) | Cluster de membros estáticos | Proposta |
