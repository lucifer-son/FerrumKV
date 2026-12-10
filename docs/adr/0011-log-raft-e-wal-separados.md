# ADR-0011: Log do Raft separado do WAL/LSM do KV

- **Estado:** Proposta
- **Data:** 2026-12-10
- **Requisitos:** RF03, RF02.4

## Contexto
O estado Raft (`currentTerm`, `votedFor`, log) e os dados do KV têm ciclos de vida diferentes: o log é truncado por snapshots e por conflitos; o KV é a máquina de estados.

## Decisão (proposta)
Manter um armazenamento próprio para o log do Raft (arquivos de segmento com CRC32, reutilizando a codificação de registros do WAL) e usar o `lsm-storage` como máquina de estados aplicada. O WAL do LSM protege a MemTable do KV; o log do Raft protege o consenso.

## Consequências
- Dois `fsync` por escrita no caminho crítico (custo medido no experimento E1).
- Truncar o log (snapshot, conflito) não toca no KV.

## Alternativas
Log Raft dentro do próprio LSM, com um único WAL: menos `fsync`, mas truncamentos viram operações do LSM e o acoplamento aumenta. Revisitar na Fase 4.
