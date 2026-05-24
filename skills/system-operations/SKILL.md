---
name: system-operations
description: Use when an operation needs elevated privileges (sudo), system/package/service changes, or network/security configuration — documents the command, reason, and rollback before executing.
---

# SYSTEM-OPERATIONS SKILL

## TRIGGER
Cuando una operación requiere:
- Permisos elevados (sudo)
- Modificaciones al sistema
- Paquetes o dependencias del sistema
- Servicios o demonios
- Configuración de red o seguridad

## COMPORTAMIENTO

### Pre-Execution Checklist

- [ ] Verificar sudo disponible
- [ ] Documentar razón de privilegio elevado
- [ ] Identificar comando exacto a ejecutar
- [ ] Planificar rollback si es reversible

### Execution Flow

```markdown
# System Operation Log
Timestamp: [ISO timestamp]
Operation: [description]
Reason: [why elevated privileges needed]

## Command
\`\`\`bash
[exact command with args]
\`\`\`

## Pre-flight
- [ ] Sudo available
- [ ] Command syntax verified
- [ ] Rollback plan exists

## Execution
[Output or error]

## Verification
[how to confirm success]

## Post-operation
[Any cleanup needed]
```

### Documentation Requirement

Cada operación sudo debe documentarse en:
1. RALPH-LOG si está en modo ralph
2. Execution log si está en autonomous-execution
3. Commit message si resulta en cambios

### Safe Commands

| Command Type | Risk | Mitigation |
|--------------|------|------------|
| apt/yum/pacman install | Dep conflicts | Check existing first |
| systemctl start/stop | Service disruption | Verify no deps |
| chmod/chown | Lockout | Be specific, avoid 777 |
| iptables/firewall | Lockout | Have rescue plan |
| dd/partition | Data loss | Triple verify target |

### UNSAFE — NEVER DO

Sin confirmación explícita del usuario:
- `rm -rf /` o cualquier variants
- `dd` en device equivocado
- `mkfs` en partición con datos
- Cualquier operación destructiva en /boot, /usr

## VERIFICATION

Después de cada operación:
1. Ejecutar comando de verificación
2. Confirmar efecto esperado
3. Verificar no hay efectos secundarios

## OUTPUT

- Operación documentada
- Resultado verificado
- Cualquier cleanup necesario listado
