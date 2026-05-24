---
description: Activa revisión de código estructurada con checklist de seguridad y calidad.
---

# /review - Solicitar code review

Activa revisión de código estructurada con checklist de seguridad y calidad.

## Uso

```
/review [archivo-o-dir]
/review --diff [commit-range]
/review --interactive
```

## Descripción

Solicita un code review completo. Por defecto revisa los cambios en working directory. El reviewer ejecuta:
1. Review de spec compliance
2. Review de code quality
3. Security audit (prompt injection, etc)
4. Generated summary con action items

## Ejemplos

```
/review                              # Revisa todos los cambios unstaged
/review src/auth/                    # Revisa directorio específico
/review --diff HEAD~3..HEAD          # Revisa últimos 3 commits
/review --interactive                # Selección interactiva de archivos
```

## Flags

| Flag | Descripción |
|------|-------------|
| `--diff [range]` | Revisa rango de commits específico |
| `--interactive` | Selección interactiva de qué revisar |
| `--severity` | Nivel mínimo de severidad a reportar |

## Skills invocados

- `code-review` - Review estructurado en dos etapas
- `systematic-debugging` - Si detecta issues, activa debugging
- `verification` - Verificación post-fixes

## Proceso de review

```
1. SPEC COMPLIANCE
   - ¿El código implementa lo especificado?
   - ¿Hay features faltantes?
   - ¿Los tests cubren los criteria?

2. CODE QUALITY
   - ¿El código es legible y mantenible?
   - ¿Hay duplicate code?
   - ¿Los nombres son descriptivos?

3. SECURITY AUDIT
   - ¿Hay prompt injection vectors?
   - ¿Hay datos sensibles hardcodeados?
   - ¿Las operaciones privileged están validadas?

4. REPORT
   - Resumen executivo
   - Lista de issues con severidad
   - Action items priorizados
```

## Ver también

- `/debug` - Activar debugging sistemático si se encuentran issues
- `skills/code-review/SKILL.md` - Documentación del skill
- `skills/verification/SKILL.md` - Verificación post-fixes