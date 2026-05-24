---
name: subagent-dispatch
description: Use when there are 2+ independent tasks that can run in parallel without shared state or sequential dependencies, and that benefit from specialized agents.
---

# SUBAGENT-DISPATCH SKILL

## TRIGGER
Cuando hay tareas independientes que:
- Pueden ejecutarse en paralelo sin dependencias
- Requieren especialización diferente
- Son suficientemente complejas para isolation
- No modifican los mismos archivos

## COMPORTAMIENTO

### Task Analysis

1. **Identificar tareas independientes**
2. **Determinar especialización requerida** (fixer, designer, explorer, etc.)
3. **Definir interfaces** entre resultados
4. **Planificar integración**

### Dispatch Protocol

Para cada tarea:

```
Prompt:
- Contexto completo del problema
- Archivos relevantes identificados
- Criterios de éxito claros
- Formato de output esperado

Constraints:
- No crear archivos fuera de scope
- No hacer commits sin aprobación
- Reportar exactamente qué se hizo
```

### Agent Selection

| Tipo de tarea | Agente APOHARA |
|---------------|----------------|
| Investigación web / evaluar alternativas | researcher |
| Implementar una tarea bien definida | implementer |
| Revisar código contra el plan | reviewer |
| Debugging / root-cause | debugger |
| Diseño / decisiones arquitectónicas | architect |
| Ejecución autónoma AFK de un plan | ralph |
| Operaciones de sistema / sudo | ops |

### Parallel Execution

Lanzar múltiples subagents concurrentemente:
1. Esperar que todos completen
2. Recopilar resultados
3. Verificar calidad
4. Integrar en solución final

### Integration

Después de resultados:
1. **Review** — Verificar cada resultado
2. **Resolve conflicts** — Si hay contradicciones
3. **Merge** — Combinar en solución coherente
4. **Verify** — Test final integrado

### Error Handling

| Situation | Action |
|-----------|--------|
| Agent fails | Retry once, then manual |
| Conflicting results | User decides priority |
| Missing info | Request clarification |
| Incomplete result | Complete manually |

## OUTPUT

- Resultados de todos los agents
- Conflicts resueltos
- Solución integrada probada
- Log de qué agent hizo qué
