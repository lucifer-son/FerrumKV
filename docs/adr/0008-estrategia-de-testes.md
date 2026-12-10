# ADR-0008: Estratégia de testes

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RNF02, RNF06

## Decisão
Combinar: testes unitários e de propriedades; simulador determinístico de cluster com sementes; testes de integração em Docker; caos com `SIGKILL`, `iptables` e `tc netem`; checker de linearizabilidade sobre históricos.

## Consequências
- Falhas encontradas na simulação são reproduzíveis pela semente.
- O simulador é um componente a mais para manter.
- Falhas de rede reais em Docker complementam, mas não substituem, a simulação.
