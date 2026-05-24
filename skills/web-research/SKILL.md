---
name: web-research
description: Use when solving a problem not documented in the codebase that needs external sources (APIs, libraries, best practices) and verifiable references; pairs with the brave-search/tavily MCP servers.
---

# WEB-RESEARCH SKILL

## TRIGGER
Cuando necesitas resolver un problema que:
- No está documentado en el codebase
- No tiene solución obvia en el contexto actual
- Requiere información externa (APIs, libraries, best practices)
- Es técnico y requiere fuentes verificables

## COMPORTAMIENTO

### Phase 1: Decompose

Identificar facets del problema:
1. Qué sabemos vs qué no sabemos
2. Qué términos de búsqueda capturan el problema
3. Qué fuentes son confiables (docs oficiales, GitHub, StackOverflow)
4. Qué soluciones alternativas existen

### Phase 2: Research (Parallel)

Para cada facet, investigación paralela:
- Official documentation
- GitHub issues/PRs relacionados
- Code examples en producción
- StackOverflow/conferencias

### Phase 3: Synthesize

Crear documento de hallazgos:

```markdown
# Research: [Topic]

## Problem
[Statement of what we're solving]

## Findings

### Option 1: [Name]
- Source: [link]
- How it works: [explanation]
- Pros: [...]
- Cons: [...]
- Confidence: High/Medium/Low

### Option 2: [Name]
...

## Recommendation
[Based on our constraints]

## Next Steps
[How to proceed with implementation]
```

## SOURCES HIERARCHY

1. **Official docs** — Mayor confianza
2. **Library source code** — Alta confianza
3. **GitHub issues** — Confirmado por maintainers
4. **Blog posts** — Validar con otras fuentes
5. **StackOverflow** — Puede estar desactualizado

## VERIFICATION

Para cada claim técnico:
- [ ] Probar en aislamiento primero
- [ ] Verificar con documentación oficial
- [ ] Testear con versión específica del tool

## LIMITACIONES

- No hacerresearch sobre temas sensibles
- No almacenar credenciales o secrets
- Verificar siempre URLs antes de usar

## OUTPUT

Research doc entregado al usuario con:
- Fuentes citadas
- Confidence levels
- Trade-offs claros
- Recomendación accionable
