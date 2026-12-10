# Glossário

| Termo | Significado |
| :--- | :--- |
| Termo (*term*) | Contador lógico que numera os mandatos de liderança no Raft |
| Quórum | Maioria simples de nós: ⌊N/2⌋ + 1 |
| Líder / Seguidor / Candidato | Papéis de um nó no Raft |
| Log replicado | Sequência ordenada de comandos aceitos pelo cluster |
| `commitIndex` | Maior índice do log confirmado por maioria |
| `lastApplied` | Maior índice já aplicado à máquina de estados |
| Election Safety | No máximo um líder por termo |
| State Machine Safety | Nenhum nó aplica comando diferente no mesmo índice |
| ReadIndex | Técnica para leituras linearizáveis sem passar pelo log |
| Linearizabilidade | Cada operação parece ocorrer instantaneamente entre início e fim, em ordem global consistente com o tempo real |
| CAP / CP | Sob partição, o sistema prioriza consistência e sacrifica disponibilidade na minoria |
| WAL | *Write-Ahead Log*: registro sequencial gravado antes de aplicar a mudança |
| MemTable | Tabela ordenada em memória que recebe escritas recentes |
| SSTable | Arquivo ordenado e imutável em disco |
| Tombstone | Marca de remoção de uma chave |
| Snapshot | Cópia do estado aplicado até um índice, usada para truncar o log |
| MTTR | Tempo médio de recuperação |
| Split-brain | Dois grupos de nós acreditando ter autoridade simultaneamente |
