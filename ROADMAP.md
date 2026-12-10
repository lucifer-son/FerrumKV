# Roadmap de Implementação — FerrumKV

Legenda de esforço: **P** (poucas sessões), **M** (algumas sessões), **G** (muitas sessões).

Método de trabalho: mentoria passo a passo. Cada passo é proposto e executado, devolvido para conferência e só então o próximo é liberado.

## Cronograma proposto (13 semanas: 10/12/2026 a ~10/03/2027)

| Fase | Duração sugerida | Observação |
| :--- | :---: | :--- |
| 0 | 1 sem | Ambiente |
| 1 | 1,5 sem | Eleição |
| 2 | 2 sem | Replicação e segurança |
| 3 | 2,5 sem | Inclui compactação |
| 4 | 1 sem | Persistência do Raft |
| 5 | 1 sem | gRPC e Docker |
| 6 | 0,5 sem | mTLS e RBAC básicos |
| 7 | 2 sem | ReadIndex, CAS, snapshots |
| 8 | 1,5 sem | Caos e experimentos |
| 9 | 1 sem | Relatório (iniciar rascunho antes) |

A soma passa de 13 semanas (≈14,5), então o plano é **apertado**. Cortes previstos, nesta ordem, se atrasar: Fase Extra (console), Pre-Vote (RF02.6), compactação em níveis (manter só a simples), E1 com menos combinações. Confirmar horas semanais disponíveis.

## Princípios

1. **Núcleo primeiro, rede depois.** O Raft nasce como máquina de estados pura e testável por simulação.
2. **Segurança antes de desempenho.** Nenhuma otimização antes de os invariantes do Raft estarem cobertos por testes.
3. **Rastreabilidade.** Todo requisito tem teste; toda decisão relevante tem ADR.
4. **MVP em camadas.** Cada fase termina com algo demonstrável.

---

## Fase 0 — Ambiente e fundação (P)

**Objetivo:** ambiente reprodutível e workspace compilando.

- Instalar/validar WSL2 (Ubuntu), Rust (`rustup`), `protoc`, Docker Desktop com integração WSL, VS Code com extensão Remote-WSL.
- Clonar o repositório no sistema de arquivos Linux.
- Criar o `Cargo.toml` do workspace e os quatro crates com um teste "olá".
- Configurar `rustfmt`, `clippy` e o CI no GitHub Actions.
- Verificar se `tc netem` e `iptables` funcionam no ambiente (dentro de contêineres Docker com `NET_ADMIN`).

**Conceitos:** workspace Cargo, crates, testes em Rust, WSL2.
**Aceite:** `cargo test --workspace` verde localmente e no CI; checklist do ambiente preenchido.
**Pendências cobertas:** P-03.
**Status:** concluída em 10/12/2026 (workspace no commit `8270db4`, CI verde no commit `ae4fd50`).

## Fase 1 — `raft-core`: eleição de líder (M)

**Objetivo:** eleger um líder por termo, com tempo lógico.

- Tipos: `NodeId`, `Term`, `LogIndex`, `Event`, `Action`, `Role`.
- Papéis Follower/Candidate/Leader, timers de eleição por ticks, `RequestVote` com a restrição de eleição, heartbeats vazios.
- Simulador determinístico: vários nós em memória, rede simulada (perda, atraso, partição) e semente de aleatoriedade fixa.

**Conceitos:** relógio lógico, Election Safety, timeouts aleatórios, regra `broadcastTime ≪ electionTimeout ≪ MTBF`.
**Aceite:** TC-RAFT-001 a 006; teste de propriedade "no máximo um líder por termo" com milhares de execuções simuladas.

## Fase 2 — `raft-core`: replicação e segurança (G)

**Objetivo:** log replicado consistente.

- `AppendEntries` com verificação de `prevLogIndex/prevLogTerm`, resolução de conflitos, `commitIndex`, `lastApplied`.
- Entrada *no-op* ao assumir a liderança; regra de não confirmar termos antigos por contagem de réplicas.
- Propriedades: Log Matching, Leader Completeness, State Machine Safety.

**Aceite:** TC-RAFT-007 a 020; teste de propriedades sob rede com perda, duplicação, reordenação e partições.

## Fase 3 — `lsm-storage`: motor de armazenamento (G+)

**Objetivo:** KV durável sozinho, sem Raft.

- Formato de registro do WAL (comprimento, CRC32, carga), recuperação com truncamento de cauda corrompida.
- MemTable ordenada com *tombstones*; flush para SSTable imutável (blocos, índice, filtro opcional); leitura que mescla MemTable e SSTables.
- Compactação de SSTables **no escopo** (P-04 resolvida): começar por compactação simples (mesclar SSTables em uma, descartando versões antigas e tombstones obsoletos) e só evoluir para níveis se sobrar tempo.

**Aceite:** TC-LSM-001 a 013, incluindo teste de crash com corte de escrita em pontos arbitrários.

## Fase 4 — Persistência do Raft e integração (M)

**Objetivo:** `currentTerm`, `votedFor` e log duráveis antes de qualquer resposta (RF03).

- Porta de armazenamento (`trait`) no núcleo; adaptador sobre `lsm-storage` conforme ADR-0011.
- Reinício de nó recupera estado e rejoin ao cluster no simulador.

**Aceite:** TC-PERS-001 a 006; simulador com crash e restart aleatórios sem violar invariantes.

## Fase 5 — Servidor gRPC, CLI e cluster em Docker (M)

**Objetivo:** cluster real de 3 nós em contêineres.

- `proto/` com serviços de pares e de cliente; Tonic; laço de eventos Tokio que alimenta o núcleo.
- Redirecionamento ao líder, CLI `put/get/delete`, `docker-compose.yml` com 3 e 5 réplicas.

**Aceite:** TC-API-001 a 008; demonstração de escrita em um nó e leitura em outro.

## Fase 6 — Segurança: mTLS e RBAC (M)

- Autoridade certificadora de desenvolvimento, certificados por nó e por cliente (Rustls).
- RBAC por identidade do certificado (ADR-0005): papéis `admin`, `writer`, `reader`.

**Aceite:** TC-SEC-001 a 008.

## Fase 7 — Semântica de cliente e snapshots (G)

- Leitura linearizável via ReadIndex (ADR-0007), `CompareAndSwap`, idempotência de escritas (sessão de cliente).
- `InstallSnapshot` e compactação do log Raft.
- Checker de linearizabilidade sobre históricos reais.

**Aceite:** TC-LIN-001 a 008, TC-SNAP-001 a 005.

## Fase 8 — Observabilidade, caos e experimentos (G)

- Métricas Prometheus; scripts de caos; experimentos E1, E2 e E3 do [plano](docs/experimentos/plano-de-experimentos.md).
- Gráficos e tabelas reprodutíveis a partir dos dados brutos.

**Aceite:** relatórios dos três experimentos com repetições e intervalos de confiança.

## Fase 9 — Relatório e fechamento (M)

- Relatório técnico (estrutura em `docs/relatorio/`), revisão dos ADRs, README final, vídeo ou demo opcional.

## Fase Extra (opcional) — Console web (M)

Só se sobrar tempo. Ver [docs/frontend](docs/frontend/console-admin.md) e ADR-0012.

---

## Pendências e decisões abertas

| ID | Pendência | Responsável | Impacto |
| :--- | :--- | :--- | :--- |
| P-01 | ~~Prazo~~ **Resolvido:** 3 meses a partir de 10/12/2026 (término aproximado em 10/03/2027). Formato de entrega (relatório, apresentação, código) ainda a confirmar | Rafael | Ver cronograma |
| P-02 | **Decidido:** licença acadêmica (texto em `LICENSE`, rascunho a revisar antes de publicar) | Rafael | Publicação no GitHub |
| P-03 | ~~`tc netem`/`iptables` disponíveis no WSL2 do aluno?~~ **Resolvido (10/12/2026):** ambos funcionam em contêiner com `NET_ADMIN` (ver `docs/dev/ambiente-wsl.md`); a partição será simulada com `DROP` na cadeia `INPUT` do destino | Fase 0 | Nenhum; alternativa de proxy de falhas dispensada |
| P-04 | **Resolvido: compactação do LSM entra no escopo** (RF03.5 passa a "deve") | Rafael | Esforço da Fase 3 |
| P-05 | Console web será feito? (ADR-0012) | Rafael | Fase Extra |
| P-06 | Mudança de membros do cluster fica fora de escopo (cluster estático)? Proposta: sim | Rafael | Simplifica Fases 2 e 7 |
| P-07 | Log Raft e KV compartilham o mesmo WAL? (ADR-0011, proposta: separados) | Fase 3/4 | Desenho do storage |
