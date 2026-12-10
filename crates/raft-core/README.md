# raft-core

Máquina de estados **pura e síncrona** do protocolo Raft. Sem rede, sem disco, sem relógio do sistema.

- **Entrada:** eventos (`Tick`, mensagens RPC, propostas de clientes).
- **Saída:** ações (enviar mensagem, persistir estado, aplicar entrada, responder cliente).
- **Decisão arquitetural:** ver [ADR-0003](../../docs/adr/0003-nucleo-deterministico-hexagonal.md).
- **Fase de implementação:** 1 (eleição), 2 (replicação e segurança), 7 (ReadIndex e snapshots).
