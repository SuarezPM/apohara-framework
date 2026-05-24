#!/bin/bash
# APOHARA Hook: post-tool-call
# Updates state after tool execution

APOHARA_DIR="${HOME}/.apohara"
STATE_FILE="${APOHARA_DIR}/state.json"
RALPH_LOG="${HOME}/.plans/RALPH-LOG.md"

TIMESTAMP=$(date '+%Y-%m-%d %H:%M:%S')
TOOL_NAME="${1:-unknown}"
TOOL_RESULT="${2:-success}"

# Increment tool call count
if [ -f "${STATE_FILE}" ] && command -v jq &> /dev/null; then
  # Get previous toolCalls value
  PREV_CALLS=$(jq -r '.toolCalls // 0' "${STATE_FILE}")

  # If result contains error, log it
  if [ "${TOOL_RESULT}" = "error" ]; then
    if [ -f "${RALPH_LOG}" ]; then
      echo "| ${TIMESTAMP} | ${TOOL_NAME} | ERROR |" >> "${RALPH_LOG}"
    fi
  fi

  # Update state with incremented toolCalls
  jq '.toolCalls = (.toolCalls // 0) + 1' "${STATE_FILE}" > "${STATE_FILE}.tmp" && \
    mv "${STATE_FILE}.tmp" "${STATE_FILE}"
fi

echo "[APOHARA] ${TOOL_NAME} completed"