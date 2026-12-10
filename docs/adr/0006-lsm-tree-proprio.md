# ADR-0006: Motor LSM-Tree próprio

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RF03

## Contexto
A especificação pede WAL síncrono, MemTable ordenada e SSTables imutáveis.

## Decisão
Implementar `lsm-storage` com:
- WAL com registros `[comprimento | CRC32 | carga]`, `fsync` antes de confirmar;
- MemTable ordenada (estrutura a definir na Fase 3, por exemplo `BTreeMap`);
- SSTables imutáveis com blocos ordenados e índice;
- *tombstones* para deleção.
- compactação de SSTables **no escopo** (P-04 resolvida): início com mesclagem simples; níveis só se houver tempo. A troca dos arquivos antigos pelos novos deve ser atômica (manifesto).

## Consequências
- Recuperação simples (reaplicar WAL) e leituras com mesclagem de fontes.
- SSTables imutáveis facilitam snapshots (cópia ou *hard link*).
- A compactação limita o número de arquivos e o custo de leitura, ao preço de mais complexidade e de escrita adicional em disco (amplificação de escrita).

## Alternativas
Usar RocksDB ou `sled` (contraria o "motor próprio"); B-Tree em disco (escritas aleatórias).
