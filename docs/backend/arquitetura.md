# Documentação de Backend — Arquitetura

## 1. Visão geral

Todos os nós executam o mesmo binário (`kv-server`). Cada nó contém um núcleo Raft puro, adaptadores de rede e um motor de armazenamento.

```text
        eventos                         ações
 gRPC ───────────►  ┌───────────────┐ ───────────►  gRPC (enviar RPC)
 timer (tick) ────► │   raft-core   │ ───────────►  Storage (persistir)
 cliente ─────────► │ (função pura) │ ───────────►  Máquina de estados (aplicar)
                    └───────────────┘ ───────────►  Cliente (responder)
```

## 2. Módulos

| Módulo | Responsabilidade | Depende de |
| :--- | :--- | :--- |
| `raft-core` | Estado Raft, regras de eleição, replicação, commit, ReadIndex, snapshots (lógica) | nada do projeto |
| `lsm-storage` | WAL, MemTable, SSTables, recuperação; também suporta o armazenamento do log Raft (ADR-0011) | nada do projeto |
| `kv-server` | Laço de eventos Tokio, adaptadores gRPC (pares e clientes), mTLS, RBAC, métricas | `raft-core`, `lsm-storage` |
| `kv-cli` | Cliente: parse de comandos, redirecionamento, formatação | contrato `proto/` |

## 3. Tipos centrais do núcleo (rascunho para a Fase 1)

```text
Event  = Tick | Message(from, RpcMessage) | Propose(command) | ReadRequest(id)
Action = Send(to, RpcMessage) | Persist(HardState/entries) | Apply(entries)
       | RespondClient(id, result) | SetTimer(...)
Role   = Follower | Candidate | Leader
HardState = { current_term, voted_for }      // sempre persistido antes de responder
```

Regra de ouro: **Persist antes de Send**. O adaptador só envia mensagens que dependem de estado após confirmar a persistência.

## 4. Fluxo de uma escrita

1. Cliente chama `Put` em qualquer nó (mTLS e RBAC verificados).
2. Se o nó não é líder: responde `NOT_LEADER` com dica.
3. Líder: `Propose` no núcleo; ação `Persist` (entrada no log, fsync); ação `Send(AppendEntries)`.
4. Seguidores persistem e respondem.
5. Maioria confirma: `commitIndex` avança; ação `Apply`.
6. Máquina de estados (LSM) aplica; líder responde sucesso.

## 5. Formatos em disco (rascunho; fixados na Fase 3)

**Registro de WAL / segmento de log**

```text
| len: u32 | crc32: u32 | payload: len bytes |
```
CRC32 cobre `payload` (e, opcionalmente, `len`). Na recuperação: leitura sequencial; primeiro registro incompleto ou com CRC inválido marca o fim útil do arquivo.

**SSTable (proposta)**

```text
[blocos de dados ordenados] [índice esparso] [rodapé: offsets + CRC + magic]
```

## 6. Configuração de um nó (proposta)

| Parâmetro | Exemplo | Observação |
| :--- | :--- | :--- |
| `node_id` | 1 | único no cluster |
| `peers` | lista de `id=endereço` | cluster estático (ADR-0013) |
| `data_dir` | `/data` | disco Linux |
| `election_timeout_ms` | 300–600 | aleatório no intervalo |
| `heartbeat_ms` | 100 | bem menor que o timeout |
| `tls.{ca,cert,key}` | caminhos | ver segurança |
| `max_memtable_bytes` | 4 MiB | gatilho de flush |
| `snapshot_threshold` | 10 000 entradas | gatilho de snapshot |

## 7. Tratamento de erros

| Situação | Resposta ao cliente |
| :--- | :--- |
| Não é líder | `NOT_LEADER` + dica de endereço |
| Sem maioria / sem líder | `UNAVAILABLE` |
| Resultado incerto (perdeu liderança no meio) | `UNKNOWN` (cliente reenvia com mesmo id de requisição) |
| Sem permissão | `PERMISSION_DENIED` |
| Chave ausente | `NOT_FOUND` |
| Parâmetros inválidos | `INVALID_ARGUMENT` |

## 8. Observabilidade

Métricas Prometheus (nomes propostos): `ferrumkv_term`, `ferrumkv_role`, `ferrumkv_commit_index`, `ferrumkv_last_applied`, `ferrumkv_request_duration_seconds` (histograma por operação), `ferrumkv_wal_fsync_seconds`, `ferrumkv_elections_total`. Logs estruturados com `node_id`, `term` e `role`.
