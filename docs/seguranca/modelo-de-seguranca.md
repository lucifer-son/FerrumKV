# Modelo de Segurança

## Ativos
Dados do KV; integridade do log e do WAL; identidade dos nós; chaves privadas.

## Controles

| Controle | Descrição | Req. |
| :--- | :--- | :--- |
| mTLS | Pares e clientes apresentam certificados da CA do cluster | RNF01.1 |
| RBAC | Papéis `admin` (tudo), `writer` (Put/Delete/CAS/Get), `reader` (Get) | RNF01.2 |
| Integridade em disco | CRC32 por registro detecta corrupção acidental | RF03.2 |
| Auditoria | Negações e falhas de handshake registradas | TC-SEC-008 |

## Ameaças (STRIDE resumido)

| Ameaça | Exemplo | Mitigação |
| :--- | :--- | :--- |
| Falsificação | Nó falso envia `AppendEntries` | mTLS + lista de pares permitidos |
| Adulteração | Alteração de arquivo de dados | CRC32 detecta acidente; **não** protege contra adversário com acesso ao disco (limitação declarada) |
| Repúdio | Cliente nega operação | Log de auditoria com identidade |
| Vazamento | Leitura sem permissão | RBAC; TLS cifra o canal |
| Negação de serviço | Inundação de requisições | Fora de escopo (limites simples de tamanho) |
| Elevação | `reader` tenta escrever | Verificação por operação no servidor |

## Limitações declaradas
CRC32 não é um mecanismo de segurança criptográfica; não há criptografia em repouso; revogação de certificados não está no escopo inicial.

## Gestão de certificados
Script em `deploy/certs/` gera CA, nós e clientes de desenvolvimento. Chaves e certificados gerados ficam fora do Git (ver `.gitignore`).
