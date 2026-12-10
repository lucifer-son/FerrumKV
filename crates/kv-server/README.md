# kv-server

Binário do nó. Adaptadores do núcleo: transporte gRPC (Tonic) com mTLS, API de cliente, RBAC, métricas Prometheus e laço de eventos (Tokio) que alimenta o `raft-core`.

- **Fase de implementação:** 5 (gRPC e cluster), 6 (mTLS e RBAC), 8 (métricas).
