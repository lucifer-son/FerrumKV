# ADR-0003: Núcleo determinístico com arquitetura hexagonal

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RNF06

## Contexto
Bugs de consenso dependem de ordem de mensagens, atrasos e falhas. Testá-los com threads e rede real é lento e não reproduzível.

## Decisão
O crate `raft-core` é uma máquina de estados síncrona: recebe `Event` (tick, mensagem, proposta) e devolve `Action` (enviar, persistir, aplicar, responder). Não usa rede, disco, threads nem relógio. O crate `kv-server` contém os adaptadores (Tonic, armazenamento, tempo real) e o laço de eventos.

## Consequências
- Testes reproduzíveis por semente, simulador de cluster em memória.
- Camada extra de tradução entre ações e efeitos reais.
- Portas (`trait`) para armazenamento e relógio definidas no núcleo.

## Alternativas
Raft acoplado a Tokio e gRPC: mais curto de escrever, muito mais difícil de testar.
