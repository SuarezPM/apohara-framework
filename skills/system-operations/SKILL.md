---
name: system-operations
description: Use when an operation needs elevated privileges (sudo), system/package/service changes, or network/security configuration — documents the command, reason, and rollback before executing.
---

# SYSTEM-OPERATIONS

## Overview

Operaciones privilegiadas (sudo, paquetes, servicios, red). Dos capas de protección:
1. **Mecánica (R2):** el hook `pre-tool` de APOHARA **ya bloquea** los comandos Bash más destructivos.
2. **Juicio (este skill):** documentar + clasificar por reversibilidad antes de ejecutar.

## Qué bloquea el pre-tool automáticamente

El hook `pre-tool` (regex sobre el comando Bash) deniega: `rm -rf /` y `~`/`$HOME`, fork bomb,
`mkfs`, `dd ... of=/dev/`, `> /dev/sd`. Ampliable por el usuario en `apohara.toml`:
```toml
[hooks.pre_tool]
deny = ["patrón-regex-extra"]
```
Si necesitás un comando que el hook bloquea, NO lo evadas — es señal de que requiere confirmación humana.

## Antes de ejecutar (sudo / sistema)
- [ ] Documentá la **razón** del privilegio elevado
- [ ] Comando exacto verificado
- [ ] Plan de rollback si es reversible
- [ ] Clasificá por reversibilidad (ver `ralph-mode`)

> Contexto del entorno: Pablo tiene `sudo NOPASSWD`. Eso permite ejecutar sin pedir contraseña, pero
> **no** elimina la regla de confirmar lo irreversible.

## Reversibilidad de ops de sistema

| Operación | Clase | Acción |
|-----------|-------|--------|
| `pacman -S` / `apt install` paquete | Reversible | Hacelo (chequeá conflictos primero) |
| `systemctl start/stop` servicio | Reversible | Hacelo (verificá deps) |
| `chmod`/`chown` específico | Reversible | Hacelo (evitá `777` y recursivo amplio) |
| `mkfs`, `dd of=/dev/`, borrar particiones/datos, `rm -rf` de paths con datos | **Irreversible** | **Blocker** — confirmación humana explícita |

## Verificación post-op
1. Ejecutá el comando de verificación
2. Confirmá el efecto esperado
3. Documentá (en `RALPH-LOG.md` si estás en ralph; en el commit si hubo cambios)

## Regla
**Reversible → ejecutá + documentá. Irreversible → blocker, nunca sin confirmación** (aunque tengas sudo).
