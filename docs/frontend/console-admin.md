# Frontend — Console de Administração (opcional)

**Estado:** extra opcional (ADR-0012). O produto principal é um backend; este documento existe para deixar a decisão e o escopo claros.

## Objetivo

Visualizar o cluster em tempo real, sem substituir a CLI.

## Escopo mínimo (somente leitura)

| Tela | Conteúdo | Fonte de dados |
| :--- | :--- | :--- |
| Topologia | Nós, papel (líder/seguidor/candidato), termo | `GET /v1/status` de cada nó |
| Replicação | `commit_index` e `last_applied` por nó | `/metrics` ou status |
| Explorador de chaves | Buscar chave (Get) | `GET /v1/keys/{key}` |
| Eventos | Eleições recentes | logs/métricas |

## Requisitos

- Depende do gateway HTTP/JSON (RF05) e de mTLS (o navegador precisa de certificado de cliente ou de um proxy autenticado).
- Sugestão de stack: página estática (HTML, TypeScript) servida por um proxy; sem framework pesado.
- Casos de teste: TC-FE-001 (renderiza nós), TC-FE-002 (destaca líder), TC-FE-003 (reflete troca de líder em até N segundos).

## Decisão de entrada

Só iniciar após a Fase 8 e com o relatório encaminhado.
