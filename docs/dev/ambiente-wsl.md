# Ambiente de Desenvolvimento — Windows + WSL2

Este checklist será executado na Fase 0, passo a passo.

## Regras importantes

1. Manter o repositório em `~/FerrumKV` (sistema de arquivos Linux), **não** em `/mnt/c/...`. Motivos: desempenho de compilação e comportamento real de `fsync`.
2. Usar VS Code com a extensão **WSL** (abrir com `code .` dentro do WSL).
3. Docker Desktop com a integração WSL ativada para a distribuição usada.

## Checklist

| Item | Comando de verificação | Esperado |
| :--- | :--- | :--- |
| WSL2 ativo | `wsl -l -v` (PowerShell) | Distribuição Ubuntu, versão 2 |
| Ferramentas de build | `gcc --version`, `make --version` | instalados |
| Rust | `rustc --version`, `cargo --version` | 1.78 ou superior |
| rustfmt / clippy | `cargo fmt --version`, `cargo clippy --version` | instalados |
| protoc | `protoc --version` | instalado |
| Git | `git --version` | instalado, `user.name` e `user.email` configurados |
| Docker | `docker run hello-world` (no WSL) | executa |
| Compose | `docker compose version` | instalado |
| Rede (P-03) | contêiner com `NET_ADMIN`: `tc qdisc add dev eth0 root netem delay 50ms` | aceita ou falha (registrar) |
| iptables (P-03) | contêiner com `NET_ADMIN`: `iptables -L` | lista regras ou falha (registrar) |
