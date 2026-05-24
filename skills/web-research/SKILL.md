---
name: web-research
description: Use when solving a problem not documented in the codebase that needs external sources (APIs, libraries, best practices) and verifiable references; pairs with the brave-search/tavily MCP servers.
---

# WEB-RESEARCH

## Overview

Investigación externa con **fuentes verificables**, usando los MCP servers de APOHARA. No adivines:
buscá, citá, y verificá antes de aplicar.

## Tools disponibles (MCP de APOHARA)

Con el daemon corriendo (`apohara daemon`) o el plugin cargado, tenés:

| Tool | Para qué |
|------|----------|
| `mcp__plugin_apohara_brave-search__brave_web_search` | búsqueda web general |
| `mcp__plugin_apohara_brave-search__brave_local_search` | búsqueda local/negocios |
| `mcp__plugin_apohara_tavily__tavily_search` | búsqueda con extracción (mejor para research técnico) |
| `mcp__plugin_apohara_tavily__tavily_extract` | extraer el contenido de una URL |
| `mcp__plugin_apohara_tavily__tavily_crawl` / `tavily_map` | recorrer un sitio/docs |

Requieren `BRAVE_API_KEY` / `TAVILY_API_KEY` en el entorno. Si faltan, esos servers dan error → usá
`WebSearch`/`WebFetch` nativos como fallback.

## Proceso

1. **Descomponer:** qué sabés vs qué no; términos de búsqueda; qué fuentes son confiables.
2. **Buscar (en paralelo):** una query por faceta. `tavily_search` para técnico; `brave_web_search` para amplio. `tavily_extract`/`WebFetch` para leer una página puntual.
3. **Sintetizar:** documento con opciones, fuentes (URLs), pros/cons y **confidence** (alta/media/baja).
4. **Verificar:** probá cada claim técnico en aislamiento antes de confiar.

## Jerarquía de fuentes
1. Docs oficiales → 2. Código fuente de la lib → 3. Issues/PRs (confirmado por maintainers) → 4. Blogs (validar) → 5. StackOverflow (puede estar desactualizado).

## Output
Doc de research con: fuentes citadas (URLs), confidence levels, trade-offs, y recomendación accionable.
Para investigación pesada/paralela → delegá en el agente `researcher` (ver `subagent-dispatch`).

## Límites
No buscar/almacenar secrets ni credenciales. Verificar URLs antes de usarlas. Distinguir hecho citado
de inferencia propia.
