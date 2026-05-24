#!/bin/bash
# APOHARA Hook: pre-tool-call
# Logs tool calls before execution

LOG_DIR="${HOME}/.apohara"
LOG_FILE="${LOG_DIR}/tool-log.txt"

# Ensure log directory exists
mkdir -p "${LOG_DIR}"

# Log timestamp and tool name
TIMESTAMP=$(date '+%Y-%m-%d %H:%M:%S')
TOOL_NAME="${1:-unknown}"

echo "[${TIMESTAMP}] PRE-TOOL: ${TOOL_NAME}" >> "${LOG_FILE}"

# Optional: enforce rules based on tool type
case "${TOOL_NAME}" in
  "Bash")
    # Check for dangerous commands
    if echo "${2}" | grep -E "(rm\s+-rf|sudo\s+rm|dropdb|truncate)" > /dev/null 2>&1; then
      echo "[${TIMESTAMP}] WARNING: Potentially dangerous command detected" >> "${LOG_FILE}"
    fi
    ;;
esac

exit 0