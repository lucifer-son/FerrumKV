# Plano de Experimentos

Princípios: repetir cada cenário várias vezes, registrar a configuração completa (CPU, disco, versão, parâmetros), versionar scripts e guardar dados brutos fora do Git (apenas resumos versionados).

## E1 — Custo do consenso (RNF05)

| Item | Definição |
| :--- | :--- |
| Hipótese | A latência de escrita cresce de 1 para 3 e 5 nós por causa do quórum e do fsync; a vazão cai |
| Variáveis | Nós: 1, 3, 5; clientes concorrentes: 1, 8, 32, 128; tamanho do valor: 128 B, 4 KiB |
| Métricas | ops/s, latência P50/P95/P99 de escrita e de leitura (ReadIndex) |
| Procedimento | Aquecimento de 30 s, medição de 120 s, 5 repetições por combinação |
| Saída | Tabela e gráficos com média e intervalo de confiança |
| Cuidados | Dados em disco Linux; registrar se fsync está ativo; mesma máquina para todos os cenários |

## E2 — Recuperação após falha do líder (RNF04)

| Item | Definição |
| :--- | :--- |
| Procedimento | Carga contínua; `SIGKILL` no líder; medir tempo até (a) novo líder eleito e (b) primeira escrita aceita |
| Variáveis | Cluster de 3 e 5 nós; `election_timeout` em 150–300, 300–600 e 600–1200 ms |
| Métricas | MTTR (a) e (b); número de escritas falhas durante a janela |
| Repetições | Mínimo 30 por configuração |
| Validação | Nenhuma escrita confirmada é perdida |

## E3 — Split-brain / partição (RNF02)

| Item | Definição |
| :--- | :--- |
| Cenário | 5 nós; isolar 2 (caso A: com o líder; caso B: sem o líder) via `iptables` |
| Verificações | Minoria recusa escritas; maioria elege líder e segue operando; após cura, logs convergem |
| Evidência | Históricos dos clientes verificados pelo checker de linearizabilidade; comparação dos estados finais dos 5 nós |
| Extra | Partição assimétrica e `netem` com perda e atraso |

## Ameaças à validade
Execução em uma única máquina (rede virtual de Docker não reflete WAN); ruído de outros processos; disco compartilhado no WSL2/Docker. Declarar no relatório.
