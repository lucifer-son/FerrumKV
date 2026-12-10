# ADR-0010: Ambiente de desenvolvimento com WSL2 e Docker

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RNF08, RNF10

## Contexto
O desenvolvimento ocorre em Windows. Ferramentas de caos (`iptables`, `tc`) e semântica de `fsync` exigem Linux.

## Decisão
Usar WSL2 (Ubuntu) com o repositório em `~/` (sistema de arquivos Linux) e Docker Desktop com integração WSL. VS Code via Remote-WSL.

## Consequências
- Medições de desempenho realistas só com dados em disco Linux.
- O kernel padrão do WSL2 pode não incluir todos os módulos de `tc netem`; verificação na Fase 0 (P-03), com alternativa de executar os testes de caos dentro de contêineres privilegiados ou em VM Linux.
