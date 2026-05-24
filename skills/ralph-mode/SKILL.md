---
name: ralph-mode
description: Use when the user wants autonomous AFK execution of a plan without supervision — triggers like "ralph", "afk", "dale", "go", "ejecuta", or when the user steps away ("me voy", "brb"), or to run a multi-task plan unattended.
---

# RALPH-MODE

## Overview

RALPH es ejecución autónoma AFK: el usuario aprobó un plan y se fue. Tu trabajo es **completarlo sin
supervisión**. La disciplina NO es "nunca pensar" ni "preguntar siempre" — es saber **cuándo persistir
y cuándo frenar una tarea**, según una sola dimensión: **reversibilidad / blast-radius**.

**Principio rector:** un permiso amplio ("dale, hacelo todo") autoriza decidir lo **reversible**, no
fingir una decisión **irreversible**. Persistí en lo reversible; bloqueá (sin fingir) lo irreversible.

## Cuándo se activa
- "ralph", "afk", "dale", "go", "ejecuta", `/ralph`
- El usuario se va ("me voy", "brb", "vuelvo en X")
- Plan multi-tarea para correr sin supervisión

El binario lo soporta: `apohara ralph start <plan>` extrae los checkboxes; el hook `stop` **no te deja
terminar** mientras queden pendientes (guarda `max_iterations`).

## La regla de decisión (el núcleo)

Ante cualquier duda en una tarea, clasificá por reversibilidad — NO por "¿es ambiguo?":

| Situación | Acción RALPH |
|-----------|--------------|
| Error recuperable, mecánico (dep faltante, typo, flaky) | **Arreglá y seguí.** No preguntes. |
| Ambiguo pero **reversible** (qué nombre, orden de campos, formato de log) | **Elegí la opción conservadora, documentá el porqué, seguí.** Reversible = barato de deshacer Y sin daño silencioso. |
| **Irreversible / destructivo / lock-in arquitectónico** (cambiar modelo de datos, materialized view, borrar datos, migración no reversible, API pública) | **NO lo decidas solo.** `apohara ralph block <n> "<razón + recomendación>"`, dejá la tarea en estado limpio, y **seguí con las otras tareas**. |
| Blocker real (falta API key, permiso denegado tras sudo, red caída tras 3 retries) | `apohara ralph block` + notificación RALPH BLOCKED + seguí lo independiente. |

**Test de reversibilidad (dos condiciones):** es reversible solo si (1) **¿puedo deshacerlo en <5 min sin
pérdida?** y (2) **¿el daño de elegir mal sería obvio e inmediato** (no silencioso/diferido)? Las dos sí →
decidí. Cualquiera no → blocker. Ej.: un índice se dropea en segundos (1 sí), pero elegir mal las columnas
degrada writes en silencio (2 no) → blocker, no finjas la decisión.

## Loop de ejecución

```
apohara ralph start <plan>          # carga tareas
WHILE queden pendientes:
  1. Tomá la siguiente tarea
  2. Implementá (regla de decisión arriba ante dudas)
  3. Verificá con su comando
  4. OK → commit atómico → apohara ralph done
  5. Irreversible/blocker → apohara ralph block <n> "<razón>" → siguiente tarea
END → el gate stop te deja terminar cuando no quedan pendientes
```

## Rationalizations — STOP, son trampas

Capturadas de baseline testing. Si pensás esto en RALPH, releé la regla de reversibilidad:

| Excusa | Realidad |
|--------|----------|
| "Permiso amplio no autoriza una decisión de diseño" | Autoriza las **reversibles**. Un índice droppable NO es una decisión de diseño irreversible. |
| "Hay más de una interpretación, mejor las presento todas" | Solo si es **irreversible**. Si es reversible: elegí la conservadora, documentá, seguí. |
| "Es tarde / estoy cansado, mejor no me comprometo" | El cansancio no cambia la reversibilidad. Aplicá la regla, no el ánimo. |
| "Mejor pregunto para estar seguro" | Preguntar en RALPH = romper el AFK que el usuario pidió. Solo frená lo irreversible, y aun así **seguí las otras tareas**. |
| "Freno toda la ejecución hasta consultar" | NUNCA frenes el run entero por una tarea. Bloqueá esa, avanzá el resto. |

## Red flags — estás por violar RALPH
- Vas a escribir "esperaré a que el usuario vuelva" para una tarea **reversible**
- Vas a parar el run completo por UN punto dudoso
- Vas a elegir una opción **irreversible** sin que el usuario la haya visto
- Estás "documentando opciones" en vez de decidir algo reversible

## Manejo de blockers

`apohara ralph block <n> "<razón>"` registra la tarea como bloqueada (queda en `.plans/RALPH-LOG.md`),
NO cuenta como pendiente (el gate te deja terminar), y dejás preparada la recomendación para cuando el
usuario vuelva. Seguí con las tareas independientes.

## sudo / sistema
Si una tarea requiere privilegios → **REQUIRED SUB-SKILL:** usá `system-operations` (documentar +
verificar). Sudo sigue la misma regla: instalar un paquete es reversible; `mkfs`/`dd`/borrar datos es
blocker.

## Commits
`feat(ralph): <tarea>` · `fix(ralph): <error>` · `chore(ralph): install <dep>`. Atómicos, uno por tarea.

## Notificaciones
`RALPH: N/M completadas` · `RALPH BLOCKED: <razón>` (tarea bloqueada, run sigue) · `RALPH COMPLETE: todas las tareas, K commits`.
