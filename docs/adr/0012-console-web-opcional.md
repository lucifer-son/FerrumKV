# ADR-0012: Console web como extra opcional

- **Estado:** Proposta
- **Data:** 2026-12-10
- **Requisitos:** RF05, RF06

## Decisão (proposta)
Não incluir frontend no caminho crítico. Se houver tempo após a Fase 8, criar um console somente leitura (topologia, líder, termo, commit index, métricas), consumindo o gateway HTTP/JSON.

## Consequências
Escopo principal protegido; o item "frontend" permanece documentado e opcional.
