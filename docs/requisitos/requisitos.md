# Requisitos do FerrumKV

**Origem:** RF01–RF03 e RNF01–RNF02 vêm da especificação técnica do Projeto 03. Os itens com sufixo (RF01.1, RNF03...) são **derivações propostas** para tornar os requisitos testáveis; devem ser validadas pelo autor.

Prioridade (MoSCoW): **M** = deve, **S** = deveria, **C** = poderia, **W** = não nesta versão.

## 1. Requisitos Funcionais

| ID | Requisito | Origem | Prior. | Fase | Verificação |
| :--- | :--- | :--- | :---: | :---: | :--- |
| RF01 | Operações CRUD linearizáveis (Put, Get, Delete, CompareAndSwap) | Spec | M | 5, 7 | TC-API, TC-LIN |
| RF01.1 | `Put(key, value)` grava e retorna sucesso só após commit por maioria | Derivado | M | 5 | TC-API-001 |
| RF01.2 | `Get(key)` retorna o último valor confirmado (ReadIndex) | Spec | M | 7 | TC-LIN-001 |
| RF01.3 | `Delete(key)` remove a chave via tombstone replicado | Derivado | M | 5 | TC-API-003 |
| RF01.4 | `CompareAndSwap(key, expected, new)` é atômico e linearizável | Spec | M | 7 | TC-LIN-004 |
| RF01.5 | Escritas repetidas do mesmo cliente não são aplicadas duas vezes (idempotência) | Derivado | S | 7 | TC-LIN-006 |
| RF01.6 | Requisição enviada a um seguidor é redirecionada ao líder (com dica de endereço) | Spec | M | 5 | TC-API-005 |
| RF02 | Eleição de líder e replicação de log (Raft) | Spec | M | 1, 2 | TC-RAFT |
| RF02.1 | `RequestVote` com restrição de eleição (log mais atualizado) | Spec | M | 1 | TC-RAFT-004 |
| RF02.2 | `AppendEntries` com verificação de consistência e resolução de conflitos | Spec | M | 2 | TC-RAFT-009 |
| RF02.3 | Líder só confirma entradas do termo corrente por contagem de réplicas | Derivado | M | 2 | TC-RAFT-014 |
| RF02.4 | `InstallSnapshot` e compactação do log | Spec | M | 7 | TC-SNAP |
| RF02.5 | Mudança dinâmica de membros do cluster | Fora da spec | W | — | — |
| RF02.6 | Pré-voto (Pre-Vote) para evitar interrupções por nó isolado | Extensão | C | 2 | TC-RAFT-021 |
| RF03 | Persistência durável em LSM-Tree | Spec | M | 3, 4 | TC-LSM, TC-PERS |
| RF03.1 | `currentTerm`, `votedFor` e entradas de log são gravados e sincronizados (fsync) antes de responder RPC | Spec | M | 4 | TC-PERS-001 |
| RF03.2 | Registros do WAL têm CRC32; cauda corrompida é detectada e truncada na recuperação | Spec | M | 3 | TC-LSM-004 |
| RF03.3 | MemTable ordenada é descarregada em SSTable imutável ao atingir limite | Spec | M | 3 | TC-LSM-006 |
| RF03.4 | Leitura mescla MemTable e SSTables respeitando tombstones | Derivado | M | 3 | TC-LSM-008 |
| RF03.5 | Compactação de SSTables (mescla, remoção de versões antigas e tombstones obsoletos) | Derivado | M | 3 | TC-LSM-011 a 013 |
| RF04 | CLI: `put`, `get`, `delete`, `cas`, `status` | Derivado | M | 5 | TC-API-007 |
| RF05 | Gateway HTTP/JSON | Spec (opcional) | C | Extra | TC-FE |
| RF06 | Console web de administração | Derivado | C | Extra | TC-FE |

## 2. Requisitos Não Funcionais

| ID | Requisito | Categoria | Prior. | Fase | Métrica / verificação |
| :--- | :--- | :--- | :---: | :---: | :--- |
| RNF01 | Autenticação mútua (mTLS) entre pares e RBAC para clientes | Segurança | M | 6 | TC-SEC |
| RNF01.1 | Conexão sem certificado válido é recusada (pares e clientes) | Segurança | M | 6 | TC-SEC-001 |
| RNF01.2 | Papéis `admin`, `writer`, `reader` com permissões distintas | Segurança | M | 6 | TC-SEC-005 |
| RNF02 | Propriedade CP: Election Safety e State Machine Safety sob partição | Consistência | M | 1–8 | TC-RAFT, TC-CHAOS |
| RNF02.1 | Partição minoritária não aceita escritas | Consistência | M | 8 | TC-CHAOS-003 |
| RNF02.2 | Sem divergência de estado após cura da partição | Consistência | M | 8 | TC-CHAOS-004 |
| RNF03 | Disponibilidade com maioria: cluster de N nós tolera ⌊(N−1)/2⌋ falhas | Disponibilidade | M | 5 | TC-CHAOS-001 |
| RNF04 | Recuperação: novo líder eleito em tempo limitado após queda do líder (meta a calibrar, ex.: < 2 s) | Desempenho | S | 8 | E2 (MTTR) |
| RNF05 | Medição de vazão e latência P50/P95/P99 com 1, 3 e 5 nós | Desempenho | M | 8 | E1 |
| RNF06 | Núcleo Raft determinístico e testável sem rede ou disco | Testabilidade | M | 1 | TC-RAFT (simulador) |
| RNF07 | Observabilidade: métricas Prometheus (termo, papel, commit index, latências) e logs estruturados | Operabilidade | S | 8 | TC-OBS-001 |
| RNF08 | Reprodutibilidade: cluster sobe com `docker compose up` e experimentos têm scripts versionados | Operabilidade | M | 5, 8 | TC-OPS-001 |
| RNF09 | Segurança de memória: sem `unsafe` fora de módulos justificados em ADR | Qualidade | S | todas | `cargo clippy`, revisão |
| RNF10 | Portabilidade: build em Linux (WSL2 e CI) | Portabilidade | M | 0 | CI |

## 3. Matriz de Rastreabilidade (resumo)

| Requisito | ADR | Fase | Casos de uso | Grupo de testes |
| :--- | :--- | :---: | :--- | :--- |
| RF01 | 0004, 0007 | 5, 7 | UC-01 a UC-05 | TC-API, TC-LIN |
| RF02 | 0002, 0003 | 1, 2, 7 | UC-06, UC-07, UC-10 | TC-RAFT, TC-SNAP |
| RF03 | 0006, 0011 | 3, 4 | UC-08, UC-09 | TC-LSM, TC-PERS |
| RNF01 | 0005 | 6 | UC-11, UC-12 | TC-SEC |
| RNF02 | 0002, 0008 | 1–8 | UC-07, UC-13 | TC-RAFT, TC-CHAOS |
| RNF05 | 0008 | 8 | UC-14 | E1 |

## 4. Fora de Escopo (nesta versão)

- Mudança dinâmica de membros (RF02.5).
- Transações multi-chave e sharding.
- Tolerância a falhas bizantinas (o Raft assume falhas por parada).
- Replicação entre regiões e leituras de seguidores com consistência relaxada.
