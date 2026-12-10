Continue como meu mentor no Projeto FerrumKV (banco chave-valor distribuído em Rust, com Raft implementado do zero e LSM-Tree próprio, UFRPE, disciplina de Projeto e Implementação de Sistemas Distribuídos).

**Estado atual**
- A documentação e a estrutura do repositório já foram criadas: README, ROADMAP, requisitos (RF/RNF), plano de testes, casos de uso, 13 ADRs, docs de backend, frontend (opcional), segurança e experimentos. Estão nos arquivos do Project ou no zip `ferrumkv-repo.zip`.
- Ainda **não existe código**: nenhum Cargo.toml, nenhum CI. Os crates `raft-core`, `lsm-storage`, `kv-server` e `kv-cli` são apenas pastas com README.
- É um backend (daemon + CLI via gRPC), não um site. O console web é um extra opcional (ADR-0012).

**Meu ambiente:** Windows com WSL2. Nível de programação: intermediário. Conhecimento prévio de Rust: [preencher: nenhum / básico / intermediário].

**Fase 0 — Ambiente e fundação (objetivo)**
1. Verificar/instalar WSL2 (Ubuntu), build-essential, Rust via rustup (com rustfmt e clippy), protoc, Git, Docker Desktop com integração WSL e VS Code com Remote-WSL.
2. Clonar o repositório `lucifer-son/FerrumKV` dentro do sistema de arquivos Linux (`~/`), nunca em `/mnt/c`.
3. Criar o Cargo workspace e os quatro crates, cada um com um teste simples.
4. Configurar rustfmt, clippy e um workflow de CI no GitHub Actions.
5. Testar `tc netem` e `iptables` dentro de contêineres Docker com NET_ADMIN e registrar o resultado (pendência P-03).
6. Aceite: `cargo test --workspace` verde localmente e no CI; checklist de `docs/dev/ambiente-wsl.md` preenchido.

**Decisões tomadas:** prazo de 3 meses a partir de 10/12/2026; compactação do LSM no escopo; licença acadêmica (texto em `LICENSE`, a revisar).

**Pendências abertas:** formato de entrega da disciplina, P-03 netem/iptables no WSL2, P-05 console web, P-06 cluster estático (proposta: sim), P-07 log Raft separado do WAL (ADR-0011, proposta).

**Regras de trabalho**
- Um passo por vez. Eu executo e te devolvo a saída (comandos, erros, prints de texto). Você confere e só então libera o próximo passo.
- Explique o porquê de cada comando antes de eu rodar, com foco em aprender.
- Ao final da Fase 0, me entregue o prompt de continuação da Fase 1 (eleição de líder no `raft-core`) e atualize o ROADMAP.

Comece pelo Passo 1 da Fase 0.
