# Modelo de prompt de continuação

Use ao final de cada fase para abrir um novo chat dentro do Project.

```text
Continue como meu mentor no Projeto FerrumKV (Raft + LSM-Tree em Rust, UFRPE).

Contexto: <resumo em 5 linhas do estado atual>
Fase concluída: <N> — <o que ficou pronto e como foi verificado>
Próxima fase: <N+1> — <objetivo>
Decisões novas (ADRs): <lista>
Pendências abertas: <lista>
Estado do repositório: <branch, últimos commits, testes passando>

Regras de trabalho: um passo por vez; eu executo e devolvo a saída; você confere antes de liberar o próximo; ao fim da fase, entregue o prompt da fase seguinte.
```
