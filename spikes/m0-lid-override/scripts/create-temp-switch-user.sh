#!/usr/bin/env bash
set -euo pipefail
USER_NAME=phinm0test
if dscl . read "/Users/$USER_NAME" >/dev/null 2>&1; then
  echo "Temporary user $USER_NAME already exists."
  exit 0
fi
cat <<'EOF'
Creating temporary standard user "phinm0test" for the fast-user-switching drill.
You will be prompted for:
  1. your administrator password;
  2. the new temporary user's password — choose a throwaway password and remember it until cleanup.
Do not use a real/password-manager secret for the temporary account.
EOF
sysadminctl -addUser "$USER_NAME" -fullName 'Phin M0 Test' interactive
if dscl . read "/Users/$USER_NAME" >/dev/null 2>&1; then
  echo "Temporary user $USER_NAME created."
else
  echo 'User creation did not complete.' >&2
  exit 1
fi
