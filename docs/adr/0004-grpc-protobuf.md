# ADR-0004: gRPC e Protobuf como contrato

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RF01, RF05

## Contexto
Precisamos de RPC tipado entre pares e com clientes, com suporte a TLS mútuo.

## Decisão
Usar Tonic e Prost, com contratos em `proto/`: serviço de pares (`RequestVote`, `AppendEntries`, `InstallSnapshot`) e serviço de cliente (`Put`, `Get`, `Delete`, `CompareAndSwap`, `Status`). Gateway HTTP/JSON fica como item opcional.

## Consequências
- Contrato versionado e geração de código.
- Dependência do `protoc` no ambiente.
- Tráfego binário dificulta inspeção manual (mitigado por `grpcurl` e logs).

## Alternativas
HTTP/JSON puro; protocolo binário próprio (mais trabalho sem ganho didático).
