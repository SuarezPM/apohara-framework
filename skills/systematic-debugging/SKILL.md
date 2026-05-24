---
name: systematic-debugging
description: Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes.
---

# SYSTEMATIC-DEBUGGING

## Overview

**Causa raíz antes del fix.** Nunca parchees el síntoma ni adivines: reproducí, localizá, confirmá la
hipótesis, recién ahí arreglá, y verificá.

## Integración APOHARA
- Comando: **`/debug`** activa este skill.
- Delegación: el agente **`debugger`** para debugging complejo en contexto aislado (ver `subagent-dispatch`).

## El ciclo

1. **Reproducir / entender:** ¿qué pasa exactamente? Conseguí el síntoma concreto (output, error, repro).
2. **Localizar:** acotá dónde NO está el bug. Bisectá: ¿falla en A y no en B? Cada observación descarta espacio.
3. **Hipótesis:** una causa concreta y **falsable**. ("X porque Y" — no "capaz es algo de Z".)
4. **Probar la hipótesis:** un experimento que la confirme o la mate. Si la mata, volvé a (3).
5. **Fix:** la causa raíz, no el síntoma.
6. **Verificar:** corré la verificación real (ver `verification`); confirmá que el síntoma desapareció.

## Anti-patrones — STOP

| Trampa | Realidad |
|--------|----------|
| "Probemos este fix a ver" | Adivinar no es debuggear. Confirmá la causa primero. |
| Arreglar el síntoma | Vuelve. Buscá por qué pasa. |
| Hipótesis vaga ("algo del entorno") | Si no es falsable, no es hipótesis. Hacela concreta. |
| Cambiar 3 cosas a la vez | No sabés cuál fue. Una variable por experimento. |

## Regla
Si no podés explicar **por qué** el fix funciona, no entendiste el bug — seguís en hipótesis, no en fix.
