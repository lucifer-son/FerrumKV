# Contrato gRPC (rascunho)

O arquivo definitivo ficará em `proto/ferrumkv.proto`, criado na Fase 5. Este documento fixa a intenção.

## Serviço de pares (`Raft`)

| RPC | Requisição (campos principais) | Resposta |
| :--- | :--- | :--- |
| `RequestVote` | `term`, `candidate_id`, `last_log_index`, `last_log_term` | `term`, `vote_granted` |
| `AppendEntries` | `term`, `leader_id`, `prev_log_index`, `prev_log_term`, `entries[]`, `leader_commit` | `term`, `success`, dica de conflito |
| `InstallSnapshot` | `term`, `leader_id`, `last_included_index`, `last_included_term`, `offset`, `data`, `done` | `term` |

## Serviço de cliente (`Kv`)

| RPC | Requisição | Resposta | Papel mínimo |
| :--- | :--- | :--- | :--- |
| `Put` | `key`, `value`, `client_id`, `request_id` | `ok` | writer |
| `Get` | `key` | `value`, `found` | reader |
| `Delete` | `key`, `client_id`, `request_id` | `ok` | writer |
| `CompareAndSwap` | `key`, `expected`, `new`, `client_id`, `request_id` | `swapped`, `current` | writer |
| `Status` | — | `node_id`, `role`, `term`, `leader_hint`, `commit_index` | admin |

Erros seguem o mapeamento da seção 7 de [arquitetura.md](arquitetura.md). `client_id` e `request_id` sustentam a idempotência (RF01.5).

## Gateway HTTP/JSON (opcional, RF05)

Mapeamento 1:1: `PUT /v1/keys/{key}`, `GET /v1/keys/{key}`, `DELETE /v1/keys/{key}`, `POST /v1/keys/{key}:cas`, `GET /v1/status`.
