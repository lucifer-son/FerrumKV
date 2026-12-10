# ADR-0002: Raft implementado do zero

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RF02, RNF02

## Contexto
A especificação exige Raft sem bibliotecas prontas de consenso, e o objetivo do projeto é aprender o algoritmo.

## Decisão
Implementar eleição, replicação, restrição de eleição e snapshots seguindo o artigo estendido de Ongaro e Ousterhout. Implementações existentes (por exemplo `raft-rs`) servem apenas como leitura de referência, nunca como dependência.

## Consequências
- Maior esforço e risco de bugs sutis, compensados por simulação determinística e checker de linearizabilidade (ADR-0008).
- Aprendizado profundo dos invariantes de segurança.

## Alternativas
Usar `raft-rs` ou `openraft`: reduz esforço, mas contraria a especificação.
