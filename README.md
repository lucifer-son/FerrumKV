# 🦀 FerrumKV — Armazenamento Chave-Valor Distribuído com Consenso Raft e LSM-Tree

[![Rust](https://img.shields.io/badge/Rust-1.78+-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Raft Consensus](https://img.shields.io/badge/Consensus-Raft-B7410E?style=flat-square)](https://raft.github.io/)
[![gRPC](https://img.shields.io/badge/RPC-gRPC_%2B_mTLS-244C5A?style=flat-square&logo=google&logoColor=white)](https://grpc.io/)
[![Storage Engine](https://img.shields.io/badge/Storage-LSM--Tree-334155?style=flat-square)](docs/adr/0006-lsm-tree-proprio.md)
[![Status](https://img.shields.io/badge/status-Fase_0_(ambiente)-orange?style=flat-square)](ROADMAP.md)


---

## 🎯 Sobre o Projeto

O **FerrumKV** é um banco de dados chave-valor distribuído, fortemente consistente (**sistema CP** no teorema CAP) e tolerante a falhas por parada (*crash-recovery*), implementado do zero em **Rust**. O projeto materializa algoritmos clássicos da literatura (*Coulouris* e *Tanenbaum*): eleição de líder, relógios lógicos (*terms*), replicação de máquina de estados via **Raft** (sem bibliotecas de consenso) e persistência durável baseada em **LSM-Tree** (*Write-Ahead Log*, *MemTable* e *SSTables*).

Cada réplica expõe uma API **gRPC** protegida por **mTLS**, redireciona escritas ao líder e oferece leituras linearizáveis.

### Que tipo de aplicação é?

É **software de infraestrutura (backend)**: um daemon de servidor mais um cliente CLI, acessados por API de rede. Não é um site. A interface web é um item **opcional** (console de administração e visualização do cluster), descrito em [docs/frontend](docs/frontend/console-admin.md).

---

## 📌 Status

| Fase | Tema | Situação |
| :--- | :--- | :--- |
| 0 | Ambiente, workspace Cargo, CI | ⏳ próxima |
| 1 | `raft-core`: eleição de líder | ⬜ |
| 2 | `raft-core`: replicação e segurança | ⬜ |
| 3 | `lsm-storage`: WAL, MemTable, SSTable | ⬜ |
| 4 | Persistência do estado Raft e integração | ⬜ |
| 5 | Servidor gRPC, CLI e cluster em Docker | ⬜ |
| 6 | mTLS e RBAC | ⬜ |
| 7 | ReadIndex, CAS, idempotência e snapshots | ⬜ |
| 8 | Observabilidade, caos e experimentos | ⬜ |
| 9 | Relatório e fechamento | ⬜ |

Detalhes, critérios de aceite e pendências: [ROADMAP.md](ROADMAP.md).

---

## 🏗️ Arquitetura de Software

**Arquitetura distribuída peer-to-peer (replicação de máquina de estados)** entre os nós e **Arquitetura Hexagonal (Ports & Adapters)** internamente, isolando o núcleo determinístico do Raft.

```text
                       [ Cliente gRPC / CLI ]
                                 | (mTLS)
                                 v
+-------------------------------------------------------------------+
|                        NÓ FERRUM-KV (Réplica)                     |
|                                                                   |
|  [ Adaptador gRPC (Tonic) ] <---> [ Núcleo Determinístico Raft ]  |
|        (Peer & Client)               (Eleição, Log, Quórum)       |
|                                                |                  |
|                                                v                  |
|                                   [ Motor Storage LSM-Tree ]      |
|                                    (WAL -> MemTable -> SSTable)   |
+-------------------------------------------------------------------+
             ^                                   ^
             | RPC AppendEntries / RequestVote   |
             +-----------------+-----------------+
                               |
             +-----------------+-----------------+
             v                                   v
      [ Réplica 02 ]                      [ Réplica 03 ]
```

Mais detalhes: [docs/backend/arquitetura.md](docs/backend/arquitetura.md).

---

## 📚 Documentação

| Documento | Conteúdo |
| :--- | :--- |
| [ROADMAP.md](ROADMAP.md) | Fases, entregáveis, critérios de aceite, pendências |
| [Requisitos](docs/requisitos/requisitos.md) | Tabelas de RF e RNF, matriz de rastreabilidade |
| [Plano de testes](docs/testes/plano-de-testes.md) | Estratégia, níveis, ambientes, casos de teste |
| [Casos de uso](docs/testes/casos-de-uso.md) | UCs e casos de teste associados |
| [ADRs](docs/adr/README.md) | Registros de decisões de arquitetura |
| [Backend](docs/backend/arquitetura.md) · [API](docs/backend/api-grpc.md) | Arquitetura interna, formatos em disco, contrato gRPC |
| [Frontend (opcional)](docs/frontend/console-admin.md) | Console web de administração |
| [Segurança](docs/seguranca/modelo-de-seguranca.md) | mTLS, RBAC, ameaças |
| [Experimentos](docs/experimentos/plano-de-experimentos.md) | Desempenho, MTTR, split-brain |
| [Ambiente (WSL2)](docs/dev/ambiente-wsl.md) | Preparação do ambiente de desenvolvimento |
| [Glossário](docs/glossario.md) | Termos de Raft, LSM e sistemas distribuídos |

---

## ✅ Alinhamento com a Ementa

| Pilar da Disciplina | Implementação no FerrumKV |
| :--- | :--- |
| **Algoritmos Distribuídos** | *Leader Election*, *Log Replication*, *Safety Rules* e *Log Compaction* (Raft) do zero. |
| **Serviços Web & Protocolos** | API gRPC tipada com Protobuf (`Put`, `Get`, `Delete`, `CompareAndSwap`) e redirecionamento ao líder. |
| **Segurança Distribuída** | mTLS entre pares e clientes, CRC32 no WAL, RBAC. |
| **Avaliação de Desempenho** | Latência com 1, 3 e 5 nós, MTTR após queda do líder, partição de rede. |

---

## 📂 Estrutura do Repositório

```text
FerrumKV/
├── crates/
│   ├── raft-core/          # Máquina de estados pura do Raft (sem I/O)
│   ├── lsm-storage/        # WAL, MemTable e SSTables
│   ├── kv-server/          # Nó: gRPC (Tonic), mTLS, RBAC, métricas
│   └── kv-cli/             # Cliente de linha de comando
├── proto/                  # Contratos gRPC (inter-nós e clientes)
├── chaos-tests/            # Scripts de partição/falha e cargas de trabalho
├── deploy/                 # Certificados de desenvolvimento e Prometheus
├── docs/                   # Requisitos, testes, ADRs, backend, frontend, segurança
├── .github/                # Modelos de issue (CI entra na Fase 0)
├── ROADMAP.md
├── CONTRIBUTING.md
└── docker-compose.yml      # Criado na Fase 5
```

O `Cargo.toml` do workspace, o `docker-compose.yml` e o CI são criados nas fases 0 e 5, durante o aprendizado.

---

## 🚀 Como Executar (alvo a partir da Fase 5)

Pré-requisitos: Rust (`rustup`), `protoc`, Docker e Docker Compose. No Windows, use **WSL2** e mantenha o repositório **dentro do sistema de arquivos Linux** (`~/`), nunca em `/mnt/c` (ver [ambiente](docs/dev/ambiente-wsl.md)).

```bash
git clone https://github.com/lucifer-son/FerrumKV.git
cd FerrumKV
cargo test --workspace          # a partir da Fase 1
docker compose up --build       # a partir da Fase 5
```

---

## 📊 Plano Experimental

1. **Custo do consenso:** vazão e latência P50/P95/P99 com 1, 3 e 5 nós.
2. **Eleição sob falha abrupta:** `SIGKILL` no líder sob carga, medindo o MTTR.
3. **Resistência a split-brain:** isolamento de 2 de 5 nós, validando a propriedade CP.

Detalhes: [docs/experimentos](docs/experimentos/plano-de-experimentos.md).

---

## 📄 Licença

Licença acadêmica: uso para estudo, ensino e pesquisa, sem fins comerciais. Texto em [LICENSE](LICENSE) (rascunho, a revisar antes da publicação).

---

## 👤 Autor

**Rafael Melo** — Graduando em Ciência da Computação na **UFRPE**
GitHub: [@lucifer-son](https://github.com/lucifer-son) · E-mail: `rafael.gamelo@ufrpe.br`
