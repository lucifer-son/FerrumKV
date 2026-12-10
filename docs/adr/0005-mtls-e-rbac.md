# ADR-0005: mTLS com Rustls e RBAC por identidade do certificado

- **Estado:** Proposta
- **Data:** 2026-12-10
- **Requisitos:** RNF01

## Contexto
Pares e clientes devem se autenticar mutuamente; clientes precisam de controle de acesso por papel.

## Decisão (proposta)
- CA própria de desenvolvimento; um certificado por nó e por cliente.
- Pares identificados pelo SAN/CN do certificado (lista de nós permitidos).
- Papéis `admin`, `writer`, `reader` mapeados a partir do CN ou de um atributo do certificado, com tabela de permissões em configuração.

## Consequências
- Sem senhas ou tokens a gerir; revogação exige novo certificado ou lista de bloqueio (fora do escopo inicial).
- Scripts de geração de certificados fazem parte do repositório (sem chaves versionadas).

## Alternativas
Tokens JWT sobre TLS simples; mais flexível, mas não atende "mTLS obrigatório".
