# Plano de Testes

## 1. Objetivo

Demonstrar que o FerrumKV cumpre os requisitos de [requisitos.md](../requisitos/requisitos.md), com ênfase nos invariantes de segurança do Raft e na linearizabilidade.

## 2. Estratégia em camadas

| Nível | O que valida | Ferramentas | Fases |
| :--- | :--- | :--- | :---: |
| Unitário | Funções puras, codificação de registros, transições locais | `cargo test` | todas |
| Propriedades | Invariantes sob entradas aleatórias | `proptest` (proposto) | 1–4 |
| Simulação determinística | Cluster inteiro em memória com rede e relógio simulados, semente fixa | Simulador próprio no workspace de testes | 1–4 |
| Integração | Nós reais com gRPC, disco e Docker | `cargo test` + `docker compose` | 5–7 |
| Linearizabilidade | Histórico de operações de clientes concorrentes | Checker (Porcupine ou modelo próprio) | 7–8 |
| Caos | Falhas de processo e rede | `SIGKILL`, `iptables`, `tc netem` | 8 |
| Segurança | mTLS e RBAC | Testes de integração com certificados válidos, inválidos e expirados | 6 |
| Desempenho | Vazão e latência | Gerador de carga próprio | 8 |

## 3. Invariantes do Raft a testar (Figura 3 do artigo)

| Invariante | Descrição | Casos |
| :--- | :--- | :--- |
| Election Safety | No máximo um líder por termo | TC-RAFT-003 |
| Leader Append-Only | Líder nunca sobrescreve nem apaga entradas do próprio log | TC-RAFT-010 |
| Log Matching | Mesmo índice e termo implica logs idênticos até ali | TC-RAFT-011 |
| Leader Completeness | Entrada confirmada em um termo está nos logs dos líderes de termos maiores | TC-RAFT-015 |
| State Machine Safety | Nenhum nó aplica comandos diferentes no mesmo índice | TC-RAFT-016 |

## 4. Ambientes

| Ambiente | Uso |
| :--- | :--- |
| Local (WSL2, repositório no sistema de arquivos Linux) | Desenvolvimento e testes unitários/simulação |
| Docker Compose (3 e 5 nós) | Integração, segurança e caos |
| GitHub Actions | `fmt`, `clippy`, testes unitários e simulação |

Observação: benchmarks de fsync só valem com o diretório de dados em disco Linux (não em `/mnt/c`).

## 5. Critérios

- **Entrada:** requisito implementado e revisado; ADR atualizado.
- **Saída por fase:** todos os TC da fase passando; sem falhas intermitentes (executar a suíte de simulação com no mínimo 1.000 sementes).
- **Falha:** qualquer violação de invariante é bloqueante.

## 6. Casos de teste

Formato: **ID**, requisito, procedimento, resultado esperado.

### 6.1 Raft — eleição e replicação (`TC-RAFT`)

| ID | Req. | Procedimento | Esperado |
| :--- | :--- | :--- | :--- |
| TC-RAFT-001 | RF02 | Iniciar 3 nós sem líder; avançar ticks | Um líder é eleito |
| TC-RAFT-002 | RF02 | Seguidor sem heartbeat além do timeout | Torna-se candidato e incrementa o termo |
| TC-RAFT-003 | RNF02 | Simular 10.000 execuções com falhas e partições | Nunca há dois líderes no mesmo termo |
| TC-RAFT-004 | RF02.1 | Candidato com log menos atualizado pede voto | Voto negado |
| TC-RAFT-005 | RF02 | Nó recebe termo maior | Atualiza termo e vira seguidor |
| TC-RAFT-006 | RF02 | Voto duplo no mesmo termo | Segundo candidato é negado |
| TC-RAFT-007 | RF02.2 | Líder envia entradas a seguidores | Seguidores acrescentam em ordem |
| TC-RAFT-008 | RF02.2 | `prevLogIndex` ausente no seguidor | Rejeita; líder recua `nextIndex` |
| TC-RAFT-009 | RF02.2 | Seguidor com entradas conflitantes | Entradas conflitantes são apagadas e substituídas |
| TC-RAFT-010 | RF02 | Líder recebe propostas | Nunca altera entradas antigas |
| TC-RAFT-011 | RF02 | Comparar logs após execução aleatória | Log Matching vale |
| TC-RAFT-012 | RF02 | Maioria replica entrada | `commitIndex` avança |
| TC-RAFT-013 | RF02 | Minoria replica entrada | `commitIndex` não avança |
| TC-RAFT-014 | RF02.3 | Entrada de termo antigo em maioria | Só é confirmada junto com entrada do termo atual |
| TC-RAFT-015 | RF02 | Troca de líder após commit | Novo líder contém a entrada confirmada |
| TC-RAFT-016 | RNF02 | Comparar sequências aplicadas por todos os nós | Nenhuma divergência por índice |
| TC-RAFT-017 | RF02 | Mensagens duplicadas e reordenadas | Estado final correto |
| TC-RAFT-018 | RF02 | Líder isolado em partição minoritária | Não confirma escritas; ao voltar, cede liderança |
| TC-RAFT-019 | RF02 | Novo líder inicia termo | Anexa entrada *no-op* |
| TC-RAFT-020 | RNF06 | Mesma semente executada duas vezes | Resultados idênticos |
| TC-RAFT-021 | RF02.6 | Nó isolado reconecta (se Pre-Vote implementado) | Não força nova eleição |

### 6.2 Armazenamento (`TC-LSM`, `TC-PERS`)

| ID | Req. | Procedimento | Esperado |
| :--- | :--- | :--- | :--- |
| TC-LSM-001 | RF03 | Gravar e ler registro no WAL | Valor idêntico |
| TC-LSM-002 | RF03.2 | Alterar 1 byte no registro | CRC detecta |
| TC-LSM-003 | RF03.2 | Cortar o arquivo no meio de um registro | Recuperação trunca a cauda e preserva o resto |
| TC-LSM-004 | RF03.2 | Corromper registro no meio do arquivo | Recuperação para no ponto corrompido e reporta |
| TC-LSM-005 | RF03 | Put/Get/Delete em memória | Semântica correta, incluindo tombstone |
| TC-LSM-006 | RF03.3 | Exceder limite da MemTable | SSTable criada; MemTable nova |
| TC-LSM-007 | RF03 | Reiniciar após flush | Dados lidos das SSTables |
| TC-LSM-008 | RF03.4 | Chave atualizada em SSTable antiga e recente | Vale a mais recente |
| TC-LSM-009 | RF03.4 | Chave apagada após existir em SSTable | Retorna ausente |
| TC-LSM-010 | RF03 | Crash injetado em pontos aleatórios (simulação de disco) | Nenhuma escrita confirmada é perdida |
| TC-LSM-011 | RF03.5 | Compactar SSTables | Mesmos dados visíveis, menos arquivos |
| TC-LSM-012 | RF03.5 | Compactar com versões antigas e tombstones | Versões antigas e tombstones obsoletos removidos |
| TC-LSM-013 | RF03.5 | Crash durante a compactação | Dados intactos após reinício (arquivos novos só valem após troca atômica) |
| TC-PERS-001 | RF03.1 | Responder voto | Estado já está em disco |
| TC-PERS-002 | RF03.1 | Reiniciar nó com termo e voto salvos | Não vota duas vezes no mesmo termo |
| TC-PERS-003 | RF03.1 | Reiniciar seguidor com log | Log recuperado; nó volta ao cluster |
| TC-PERS-004 | RF03 | Reiniciar o cluster inteiro | Dados confirmados permanecem |
| TC-PERS-005 | RF03 | Simulador com crash/restart aleatórios | Invariantes mantidos |

### 6.3 API e cliente (`TC-API`, `TC-LIN`, `TC-SNAP`)

| ID | Req. | Procedimento | Esperado |
| :--- | :--- | :--- | :--- |
| TC-API-001 | RF01.1 | Put no líder | Sucesso; valor replicado em todos |
| TC-API-002 | RF01.2 | Get de chave existente | Valor correto |
| TC-API-003 | RF01.3 | Delete e Get | Ausente |
| TC-API-004 | RF01 | Get de chave inexistente | `NOT_FOUND` |
| TC-API-005 | RF01.6 | Put enviado a seguidor | Redirecionado ou rejeitado com endereço do líder |
| TC-API-006 | RF01 | Put sem líder disponível | Erro de indisponibilidade, sem aceitar a escrita |
| TC-API-007 | RF04 | Comandos da CLI | Saídas e códigos de retorno corretos |
| TC-API-008 | RF01 | Chave/valor acima do limite | Erro de validação |
| TC-LIN-001 | RF01.2 | Líder deposto lê enquanto novo líder escreve | Leitura obsoleta é impossível |
| TC-LIN-002 | RF01 | 10 clientes concorrentes, 5 minutos | Histórico linearizável |
| TC-LIN-003 | RF01 | Mesmo teste com troca de líder | Histórico linearizável |
| TC-LIN-004 | RF01.4 | CAS concorrente na mesma chave | Exatamente um vence |
| TC-LIN-005 | RF01.4 | CAS com valor esperado incorreto | Falha sem modificar |
| TC-LIN-006 | RF01.5 | Reenvio da mesma escrita após timeout | Aplicada uma vez |
| TC-LIN-007 | RF01.2 | Leitura após escrita confirmada (mesmo cliente) | Vê a escrita |
| TC-LIN-008 | RF01 | Checker com falha injetada de propósito (leitura local sem ReadIndex) | Checker detecta violação |
| TC-SNAP-001 | RF02.4 | Log excede limite | Snapshot criado; log truncado |
| TC-SNAP-002 | RF02.4 | Seguidor atrasado além do snapshot | Recebe `InstallSnapshot` e alcança o líder |
| TC-SNAP-003 | RF02.4 | Crash durante instalação | Estado consistente após reinício |
| TC-SNAP-004 | RF02.4 | Snapshot e leitura concorrentes | Sem leituras inconsistentes |
| TC-SNAP-005 | RF02.4 | Reiniciar após snapshot | Estado completo recuperado |

### 6.4 Segurança (`TC-SEC`)

| ID | Req. | Procedimento | Esperado |
| :--- | :--- | :--- | :--- |
| TC-SEC-001 | RNF01.1 | Cliente sem certificado | Handshake recusado |
| TC-SEC-002 | RNF01.1 | Certificado de outra CA | Recusado |
| TC-SEC-003 | RNF01.1 | Certificado expirado | Recusado |
| TC-SEC-004 | RNF01.1 | Nó externo tenta `AppendEntries` | Recusado |
| TC-SEC-005 | RNF01.2 | `reader` tenta Put | Permissão negada |
| TC-SEC-006 | RNF01.2 | `writer` tenta operação administrativa | Permissão negada |
| TC-SEC-007 | RNF01.2 | `admin` executa tudo | Permitido |
| TC-SEC-008 | RNF01 | Tentativa negada | Registrada em log com identidade e operação |

### 6.5 Caos, desempenho e operação (`TC-CHAOS`, `TC-OBS`, `TC-OPS`)

| ID | Req. | Procedimento | Esperado |
| :--- | :--- | :--- | :--- |
| TC-CHAOS-001 | RNF03 | `SIGKILL` no líder sob carga | Novo líder; escritas voltam a ser aceitas |
| TC-CHAOS-002 | RNF03 | Derrubar 2 de 5 nós | Cluster segue operando |
| TC-CHAOS-003 | RNF02.1 | Isolar 2 de 5 nós (incluindo o líder) | Minoria recusa escritas; maioria elege líder |
| TC-CHAOS-004 | RNF02.2 | Curar a partição | Logs convergem; sem divergência |
| TC-CHAOS-005 | RNF03 | Atraso e perda de pacotes (`netem`) | Sem violação de invariantes |
| TC-CHAOS-006 | RNF02 | Partição assimétrica (A vê B, B não vê A) | Election Safety preservada |
| TC-OBS-001 | RNF07 | Consultar `/metrics` | Métricas de termo, papel e commit presentes |
| TC-OPS-001 | RNF08 | `docker compose up` em máquina limpa | Cluster saudável em tempo razoável |
