# Ambiente de Desenvolvimento — Windows + WSL2

Checklist executado na Fase 0 em 10/12/2026. A coluna **Resultado** registra o que foi medido no ambiente do projeto.

## Regras importantes

1. Manter o repositório em `~/FerrumKV` (sistema de arquivos Linux), **não** em `/mnt/c/...`. Motivos: desempenho de compilação e comportamento real de `fsync`.
2. Usar VS Code com a extensão **WSL** (abrir com `code .` dentro do WSL).
3. Docker Desktop com a integração WSL ativada para a distribuição usada.

## Checklist

| Item | Comando de verificação | Esperado | Resultado (10/12/2026) |
| :--- | :--- | :--- | :--- |
| WSL2 ativo | `wsl -l -v` (PowerShell) | Distribuição Ubuntu, versão 2 | Ubuntu em WSL2, kernel `6.6.114.1-microsoft-standard-WSL2` |
| Ferramentas de build | `gcc --version`, `make --version` | instalados | gcc 15.2, make 4.4.1 |
| Rust | `rustc --version`, `cargo --version` | 1.78 ou superior | 1.100.1 |
| rustfmt / clippy | `cargo fmt --version`, `cargo clippy --version` | instalados | rustfmt 1.11.0, clippy 0.1.100 |
| protoc | `protoc --version` | instalado | 3.21.12 |
| Git | `git --version` | instalado, `user.name` e `user.email` configurados | 2.53, identidade e `core.autocrlf=input` configurados |
| GitHub CLI | `gh auth status` | autenticado | usuário `lucifer-son`, HTTPS, escopos `repo` e `workflow` |
| Docker | `docker run hello-world` (no WSL) | executa | Docker 29.9.3, `hello-world` ok |
| Compose | `docker compose version` | instalado | v5.7.0 |
| Workspace e CI | `cargo test --workspace` (local) e GitHub Actions | verde | verde nos dois (commits `8270db4` e `ae4fd50`) |
| Rede (P-03) | contêiner com `NET_ADMIN`: `tc qdisc add dev eth0 root netem delay 50ms` | aceita ou falha (registrar) | **Aceita.** Testado com `delay 100ms` (Alpine + `iproute2`): RTT de ~0,6 ms para ~100,5 ms, 0% de perda |
| iptables (P-03) | contêiner com `NET_ADMIN`: `iptables -L` | lista regras ou falha (registrar) | **Funciona.** v1.8.13, backend `nf_tables`. `DROP` na cadeia `INPUT` do destino: 100% de perda silenciosa e contador de pacotes da regra sobe |

## Notas de uso

- O comando `docker` dentro do WSL só existe com o Docker Desktop em execução e a integração ativa. Verificar com `docker ps` antes de qualquer passo com contêineres.
- Para simular partição de rede (experimento E3), descartar pacotes na cadeia `INPUT` do **destino**. Um `DROP` na cadeia `OUTPUT` do remetente faz o kernel local devolver `Operation not permitted` ao programa, o que não é o comportamento de uma partição real.
- O atraso do `netem` age na saída da interface. Aplicado em um só contêiner, afeta apenas um sentido (enlace assimétrico); no `ping` o RTT sobe só pelo atraso desse sentido.
- Pendente para a Fase 8: validar `netem loss` e `netem reorder`, que usam o mesmo módulo do kernel.
