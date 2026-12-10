# ADR-0007: Leituras linearizáveis via ReadIndex

- **Estado:** Aceita
- **Data:** 2026-12-10
- **Requisitos:** RF01.2

## Contexto
Ler localmente no líder pode devolver dados obsoletos se ele foi deposto sem saber. Análises públicas do etcd mostram esse tipo de problema em versões antigas.

## Decisão
Implementar ReadIndex: o líder só atende leituras depois de ter confirmado entrada do próprio termo (por isso o *no-op*), registrar o `commitIndex`, confirmar liderança com a maioria e aguardar a aplicação até esse índice.

## Consequências
- Leituras custam uma rodada de confirmação com a maioria.
- O checker de linearizabilidade deve incluir um teste com leitura local defeituosa (TC-LIN-008) para provar que detecta o erro.

## Alternativas
Passar leituras pelo log (mais lento); leases baseados em relógio (dependem de sincronia de tempo; fora do escopo).
