---
description: Activa debugging sistemático con tracking de hipótesis y resultados.
---

# /debug - Activar debugging sistemático

Activa el proceso de debugging sistemático con tracking de hipótesis y resultados.

## Uso

```
/debug [contexto]
/debug --hypothesis [texto]
/debug --trace
```

## Descripción

Activa el workflow de debugging sistemático. Ideal para errores complejos o bugs que no son obvios. El debugger:
1. Recopila contexto del error
2. Genera hipótesis
3. Ejecuta tests controlada
4. Itera hasta identificar la causa raíz

## Ejemplos

```
/debug                              # Usa último error disponible
/debug Fallo en autenticación       # Contexto específico
/debug --hypothesis "El token JWT   # Hypothesis inicial
         no se valida correctamente"
/debug --trace                      # Activa trace completo
```

## Flags

| Flag | Descripción |
|------|-------------|
| `--hypothesis [text]` | Define hypothesis inicial |
| `--trace` | Activa trace detallado de ejecución |
| `--isolate` | Aísla el componente problemático |

## Skills invocados

- `systematic-debugging` - Workflow de debugging estructurado
- `verification` - verificar después de cada fix
- `subagent-dispatch` - Invoca researcher si necesita web search

## Proceso de debugging

```
1. RECOPILAR
   - Stack trace completo
   - Logs relevantes
   - Configuración actual
   - Pasos para reproducir

2. HIPÓTESIS
   - Lista de posibles causas
   - Priorizadas por probabilidad
   - Cada una testeable

3. TEST
   - Ejecutar test específico
   - Verificar resultado contra expectativa
   - Documentar findings

4. ITERAR
   - Si falló: siguiente hipótesis
   - Si éxito: documentar root cause
   - Aplicar fix verificado

5. VERIFICAR
   - Ejecutar tests de regresión
   - Verificar que no se rompió nada
```

## Ver también

- `/review` - Code review después de fixes
- `skills/systematic-debugging/SKILL.md` - Documentación del skill