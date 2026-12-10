# ADR-0001: Rust como linguagem principal

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RNF09, RNF10

## Contexto
O projeto combina concorrência, I/O em disco e protocolo de consenso, onde erros de memória e corridas de dados são especialmente danosos. A especificação recomenda Rust (Edition 2021).

## Decisão
Usar Rust estável (1.78 ou superior), Edition 2021, com `rustfmt` e `clippy` obrigatórios no CI.

## Consequências
- Segurança de memória e ausência de *data races* em código seguro.
- Curva de aprendizado (propriedade, empréstimos, `async`), mitigada pela mentoria passo a passo.
- `unsafe` só com justificativa registrada.

## Alternativas
Go (mais simples, usado no curso do MIT, mas fora da especificação); C++ (sem garantias de segurança de memória).
