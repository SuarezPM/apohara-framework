#!/bin/bash
# APOHARA Hook: notification
# Displays system notifications

NOTIFICATION="${1:-}"
LOG_DIR="${HOME}/.apohara"
STATE_FILE="${LOG_DIR}/state.json"

case "${NOTIFICATION}" in
  "RALPH_BLOCKED")
    echo "🔴 [APOHARA] RALPH BLOCKED - Review required"
    # Could trigger desktop notification here
    ;;
  "RALPH_COMPLETE")
    echo "🟢 [APOHARA] RALPH COMPLETE - All tasks done"
    ;;
  "CONTEXT_HIGH")
    echo "🟡 [APOHARA] Context usage high - consider cleanup"
    ;;
  *)
    echo "[APOHARA] Notification: ${NOTIFICATION}"
    ;;
esac

exit 0