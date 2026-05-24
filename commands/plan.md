---
description: Genera un plan estructurado de implementación basado en la conversación actual.
---

# /plan - Generar plan de implementación

Genera un plan estructurado de implementación basado en la conversación actual.

## Uso

```
/plan [opciones]
/plan --from-chat
/plan --interactive
```

## Descripción

Genera un plan de implementación en `.plans/` siguiendo el workflow:
1. Analiza el contexto de la conversación
2. Invoca el skill `brainstorming` para clarify objetivos
3. Invoca el skill `writing-plans` para documentar el plan
4. Crea el archivo `.plans/{timestamp}-{slug}.md`

## Ejemplos

```
/plan                              # Genera plan desde contexto actual
/plan --from-chat                  # Usa historial de chat completo
/plan --interactive                # Modo interactivo con preguntas
```

## Flags

| Flag | Descripción |
|------|-------------|
| `--from-chat` | Incluye todo el historial de conversación |
| `--interactive` | Pregunta por cada decisión de diseño |
| `-o, --output` | Especifica nombre del archivo de salida |

## Skills invocados

- `brainstorming` - Clarifica objetivos y constraints
- `writing-plans` - Genera documento estructurado
- `subagent-dispatch` - Delega investigación si es needed

## Formato del plan generado

```markdown
# Plan: {título}

## Contexto
{resumen del problema}

## Objetivos
- [ ] {objective 1}
- [ ] {objective 2}

## Tareas
1. **{task}** - {descripción}
   - Criteria: {cómo verificar completion}

## Orden de ejecución
{dependency graph si existe}

## Verificación
{commands para validar el resultado}
```

## Ver también

- `/ralph` - Ejecutar el plan generado
- `/done` - Finalizar y limpiar después de ejecutar
- `skills/writing-plans/SKILL.md` - Documentación del skill