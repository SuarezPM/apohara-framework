---
description: Finaliza la sesión de trabajo, limpia recursos y crea PR si hay cambios.
---

# /done - Finalizar trabajo y limpiar

Finaliza la sesión de trabajo, limpia recursos y crea PR si hay cambios.

## Uso

```
/done
/done --pr [branch-name]
/one --keep-state
```

## Descripción

Ejecuta el workflow de finishing-branch:
1. Verifica que todas las tareas del plan están completadas
2. Ejecuta tests finales
3. Limpia recursos temporales
4. Crea PR con los cambios
5. Reporta resumen de trabajo realizado

## Ejemplos

```
/done                              # Finaliza y crea PR
/done --pr mi-feature               # PR desde branch específica
/done --keep-state                  # Mantiene estado para sesión siguiente
```

## Flags

| Flag | Descripción |
|------|-------------|
| `--pr [branch]` | Especifica branch para el PR (default: actual) |
| `--keep-state` | No limpia `.apohara/` state |
| `--skip-tests` | Omite tests finales (solo en emergencia) |
| `--force` | Fuerza cleanup aunque haya errores |

## Skills invocados

- `finishing-branch` - Workflow completo de cleanup
- `verification` - Tests finales antes dePR
- `code-review` - Auto-review antes de crear PR

## Checklist antes de crear PR

```
□ Todas las tareas del plan completadas
□ Tests pasando (unit + integration)
□ No hay linter warnings
□ Code review aprobado
□ CHANGELOG.md actualizado
□ Documentación actualizada
□ Branch limpio (sin commits temporales)
```

## Ver también

- `/plan` - Generar plan de implementación
- `/ralph` - Ejecutar plan en modo AFK
- `skills/finishing-branch/SKILL.md` - Documentación del skill