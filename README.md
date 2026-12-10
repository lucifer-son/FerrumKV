# 🦀 FerrumKV — Armazenamento Chave-Valor Distribuído com Consenso Raft e LSM-Tree

[![Rust](https://img.shields.io/badge/Rust-1.78+-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Raft Consensus](https://img.shields.io/badge/Consensus-Raft-B7410E?style=flat-square)](https://raft.github.io/)
[![gRPC](https://img.shields.io/badge/RPC-gRPC_%2B_mTLS-244C5A?style=flat-square&logo=google&logoColor=white)](https://grpc.io/)
[![Storage Engine](https://img.shields.io/badge/Storage-LSM--Tree-334155?style=flat-square)](#)

> Projeto desenvolvido no âmbito da disciplina de **Projeto e Implementação de Sistemas Distribuídos** — Bacharelado em Ciência da Computação (**UFRPE**).

---

## 🎯 Sobre o Projeto

O **FerrumKV** é um banco de dados chave-valor distribuído, fortemente consistente (**sistema CP** no teorema CAP) e tolerante a falhas por parada (*crash-recovery*), implementado do zero em **Rust**. O projeto materializa os algoritmos fundamentais da literatura clássica de Sistemas Distribuídos (*Coulouris* e *Tanenbaum*): eleição de líder, relógios lógicos (*terms*), replicação de máquina de estados via protocolo **Raft** e persistência durável em disco baseada em **LSM-Tree** (*Write-Ahead Log*, *MemTable* e *SSTables*).

Cada réplica expõe uma API de serviço web baseada em **gRPC** protegida por **mTLS**, roteando operações de escrita para o líder atual e garantindo leituras linearizáveis.

---

## 🏗️ Arquitetura de Software

O sistema utiliza **Arquitetura Distribuída Peer-to-Peer (Replicação de Máquina de Estados)** entre os nós do cluster e **Arquitetura Hexagonal (Ports & Adapters)** internamente para isolar o núcleo determinístico do protocolo Raft:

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

---

## ✅ Requisitos e Alinhamento com a Ementa

| Pilar da Disciplina | Implementação no FerrumKV |
| :--- | :--- |
| **Algoritmos Distribuídos** | Implementação do zero de *Leader Election*, *Log Replication*, *Safety Rules* e *Log Compaction* (Raft). |
| **Serviços Web & Protocolos** | Exposição de API gRPC tipada com Protobuf (`Put`, `Get`, `Delete`, `CompareAndSwap`) e redirecionamento de líder. |
| **Segurança Distribuída** | Autenticação mútua (**mTLS**) entre pares do cluster, verificação de integridade CRC32 no WAL e controle de acesso (RBAC). |
| **Avaliação de Desempenho** | Medição de latência sob quórum (1 vs. 3 vs. 5 nós), tempo de recuperação (MTTR) após queda de líder e testes de partição de rede. |

---

## 📂 Estrutura Prevista do Repositório

```text
ferrumkv/
├── crates/
│   ├── raft-core/          # Máquina de estados pura do consenso Raft (sem I/O)
│   ├── lsm-storage/        # Write-Ahead Log (WAL), MemTable e SSTables em disco
│   ├── kv-server/          # Servidor gRPC (Tonic), camada de rede e telemetria
│   └── kv-cli/             # Cliente de linha de comando para operações e administração
├── proto/                  # Definições gRPC para comunicação inter-nós e clientes
├── chaos-tests/            # Scripts de partição de rede (iptables / Docker) e carga
└── docker-compose.yml      # Cluster local de 3 ou 5 réplicas com Prometheus
```

---

## 🚀 Como Executar (Ambiente de Desenvolvimento)

### Pré-requisitos
- Rust (`rustup`, `cargo`)
- Protocol Buffers Compiler (`protoc`)
- Docker e Docker Compose

### Passos iniciais
```bash
# 1. Clonar o repositório
git clone https://github.com/lucifer-son/ferrumkv.git
cd ferrumkv

# 2. Executar testes unitários determinísticos da máquina de estados Raft
cargo test --workspace

# 3. Subir um cluster de 3 nós em contêineres Docker
docker compose up --build
```

---

## 📊 Plano Experimental de Desempenho e Falhas

1. **Custo do Consenso:** Comparação de vazão (ops/s) e latência P50/P95/P99 entre 1 nó (sem consenso), 3 nós (tolera 1 falha) e 5 nós (tolera 2 falhas).
2. **Eleição sob Falha Abrupta:** Encerramento forçado (`SIGKILL`) do nó líder sob carga contínua e medição do tempo de convergência para o novo líder.
3. **Resistência a Split-Brain:** Particionamento da rede isolando a minoria dos nós, validando a propriedade CP (recusa de escritas na partição minoritária e convergência após cura da rede).

---

## 👤 Autor

**Rafael Melo** — Graduando em Ciência da Computação na **UFRPE**  
GitHub: [@lucifer-son](https://github.com/lucifer-son) · E-mail: `rafael.gamelo@ufrpe.br`
