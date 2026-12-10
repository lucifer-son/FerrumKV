# Casos de Uso e Casos de Teste Associados

**Atores:** Cliente (aplicação ou CLI), Administrador, Nó (réplica), Operador de caos (script de teste).

| ID | Caso de uso | Ator | Requisitos |
| :--- | :--- | :--- | :--- |
| UC-01 | Gravar valor | Cliente | RF01.1 |
| UC-02 | Ler valor com linearizabilidade | Cliente | RF01.2 |
| UC-03 | Remover chave | Cliente | RF01.3 |
| UC-04 | Atualização condicional (CAS) | Cliente | RF01.4 |
| UC-05 | Ser redirecionado ao líder | Cliente | RF01.6 |
| UC-06 | Eleger líder | Nó | RF02, RF02.1 |
| UC-07 | Replicar e confirmar entrada | Nó | RF02.2, RF02.3, RNF02 |
| UC-08 | Recuperar nó após crash | Nó | RF03, RF03.1 |
| UC-09 | Descarregar MemTable em SSTable | Nó | RF03.3 |
| UC-10 | Compactar log com snapshot | Nó | RF02.4 |
| UC-11 | Autenticar com mTLS | Cliente, Nó | RNF01.1 |
| UC-12 | Autorizar operação por papel | Cliente | RNF01.2 |
| UC-13 | Operar sob partição de rede | Nó, Operador de caos | RNF02.1, RNF02.2 |
| UC-14 | Medir desempenho | Operador de caos | RNF05 |
| UC-15 | Consultar status e métricas | Administrador | RNF07, RF04 |

---

## UC-01 Gravar valor

- **Pré-condição:** cliente autenticado com papel `writer` ou `admin`; cluster com líder e maioria ativa.
- **Fluxo principal:** (1) cliente envia `Put(k, v)` a qualquer nó; (2) se não for líder, vai ao UC-05; (3) líder anexa entrada ao log e persiste (UC-07); (4) após commit por maioria, aplica ao motor de armazenamento; (5) responde sucesso.
- **Fluxos alternativos:** A1: sem líder, erro `UNAVAILABLE` sem aplicar a escrita. A2: líder perde liderança antes do commit, cliente recebe erro de resultado incerto e pode reenviar (idempotência, RF01.5). A3: chave ou valor acima do limite, erro de validação.
- **Pós-condição:** valor visível a qualquer leitura linearizável posterior.
- **Testes:** TC-API-001, 006, 008; TC-LIN-006, 007.

## UC-02 Ler valor com linearizabilidade

- **Pré-condição:** cliente com papel `reader` ou superior.
- **Fluxo principal:** (1) `Get(k)` chega ao líder; (2) líder registra o `commitIndex` atual (readIndex); (3) confirma que ainda é líder junto à maioria; (4) aguarda `lastApplied ≥ readIndex`; (5) lê do motor e responde.
- **Alternativos:** A1: nó não é líder, redireciona (UC-05). A2: líder não consegue confirmar maioria, erro `UNAVAILABLE`. A3: chave inexistente, `NOT_FOUND`.
- **Pós-condição:** resposta reflete todas as escritas confirmadas antes do início da leitura.
- **Testes:** TC-API-002, 004; TC-LIN-001, 002, 003, 007, 008.

## UC-03 Remover chave

- **Fluxo:** igual ao UC-01 com operação `Delete`, replicada como *tombstone*. Leituras seguintes retornam `NOT_FOUND`.
- **Testes:** TC-API-003; TC-LSM-009.

## UC-04 Atualização condicional (CAS)

- **Fluxo principal:** líder replica `CAS(k, esperado, novo)`; ao aplicar, compara o valor atual com o esperado; se igual, substitui e responde `swapped=true`; senão responde `swapped=false` com o valor atual.
- **Observação:** a comparação ocorre na aplicação, em ordem de log, o que garante atomicidade.
- **Testes:** TC-LIN-004, 005.

## UC-05 Ser redirecionado ao líder

- **Fluxo:** nó que não é líder responde com `NOT_LEADER` e o endereço do líder conhecido (se houver); o cliente tenta o endereço indicado. A CLI faz isso automaticamente, com limite de tentativas.
- **Alternativo:** líder desconhecido, o cliente tenta outro nó após espera com recuo exponencial.
- **Testes:** TC-API-005, 006.

## UC-06 Eleger líder

- **Gatilho:** seguidor não recebe heartbeat dentro do timeout aleatório.
- **Fluxo:** (1) vira candidato, incrementa termo, vota em si e persiste; (2) envia `RequestVote`; (3) com maioria, vira líder, envia heartbeat e anexa *no-op*; (4) demais nós reconhecem.
- **Alternativos:** A1: empate de votos, novo timeout. A2: recebe `AppendEntries` de líder com termo igual ou maior, volta a seguidor. A3: candidato com log desatualizado, voto negado pelos demais.
- **Testes:** TC-RAFT-001 a 006, 019.

## UC-07 Replicar e confirmar entrada

- **Fluxo:** líder envia `AppendEntries`; seguidores validam `prevLogIndex/prevLogTerm`, persistem e confirmam; ao atingir maioria com entrada do termo corrente, o líder avança `commitIndex`; todos aplicam em ordem.
- **Alternativos:** A1: rejeição por inconsistência, líder recua `nextIndex`. A2: seguidor lento, segue recebendo em lote. A3: seguidor atrás do snapshot, `InstallSnapshot` (UC-10).
- **Testes:** TC-RAFT-007 a 018.

## UC-08 Recuperar nó após crash

- **Fluxo:** (1) nó reinicia; (2) lê WAL, descarta cauda corrompida; (3) reconstrói MemTable e carrega SSTables; (4) restaura `currentTerm`, `votedFor`, log; (5) inicia como seguidor e recebe entradas faltantes.
- **Testes:** TC-LSM-003, 004, 007, 010; TC-PERS-001 a 005.

## UC-09 Descarregar MemTable em SSTable

- **Fluxo:** ao atingir o limite, a MemTable vira imutável, é escrita em SSTable ordenada com índice, sincronizada em disco, e o trecho correspondente do WAL passa a ser descartável.
- **Testes:** TC-LSM-006, 007, 008.

## UC-10 Compactar log com snapshot

- **Fluxo:** (1) log excede o limite; (2) nó captura snapshot do estado aplicado até o índice `i`; (3) descarta entradas até `i`; (4) para seguidor atrasado além de `i`, o líder envia `InstallSnapshot` em partes.
- **Testes:** TC-SNAP-001 a 005.

## UC-11 Autenticar com mTLS

- **Fluxo:** cliente e servidor trocam certificados assinados pela CA do cluster; identidade extraída do certificado.
- **Alternativos:** certificado ausente, inválido, de outra CA ou expirado, handshake recusado.
- **Testes:** TC-SEC-001 a 004.

## UC-12 Autorizar operação por papel

- **Fluxo:** a identidade do certificado é mapeada a um papel; a operação solicitada é comparada com a matriz de permissões; negação gera erro `PERMISSION_DENIED` e registro em log.
- **Testes:** TC-SEC-005 a 008.

## UC-13 Operar sob partição de rede

- **Fluxo:** com 5 nós, isolam-se 2 (podendo incluir o líder). A maioria (3) elege líder e segue aceitando escritas; a minoria recusa escritas. Ao curar a rede, nós da minoria truncam entradas não confirmadas e alcançam o líder.
- **Testes:** TC-CHAOS-003, 004, 006; TC-RAFT-018.

## UC-14 Medir desempenho

- **Fluxo:** gerador de carga executa cenários com 1, 3 e 5 nós; coleta latências por operação e vazão; grava dados brutos e resumos.
- **Testes:** experimento E1 (ver plano de experimentos).

## UC-15 Consultar status e métricas

- **Fluxo:** administrador consulta `kv-cli status` (papel, termo, líder, commit index) e o endpoint de métricas Prometheus.
- **Testes:** TC-API-007; TC-OBS-001.
