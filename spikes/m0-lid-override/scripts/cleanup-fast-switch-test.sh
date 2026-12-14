#!/usr/bin/env bash
set -u
echo 'Cleaning up fast-user-switching drill state.'
kill 65715 2>/dev/null || true
pkill -f 'PhinM0Spike.*desktop-switch-drill' 2>/dev/null || true
echo 'Enter sudo password if prompted; this removes only the throwaway phinm0test user and temporary switching settings.'
sudo -v || exit 1
sudo pkill -u phinm0test 2>/dev/null || true
sleep 2
if dscl . read /Users/phinm0test >/dev/null 2>&1; then
  sudo sysadminctl -deleteUser phinm0test 2>&1 || echo 'warning: user deletion failed'
fi
sudo defaults delete /Library/Preferences/.GlobalPreferences MultipleSessionEnabled 2>/dev/null || true
defaults -currentHost delete com.apple.controlcenter UserSwitcher 2>/dev/null || true
defaults delete .GlobalPreferences userMenuExtraStyle 2>/dev/null || true
killall ControlCenter 2>/dev/null || true
{
 echo "cleaned_at: $(date -u +'%Y-%m-%dT%H:%M:%SZ')"
 echo "user_exists_after: $(dscl . read /Users/phinm0test >/dev/null 2>&1 && echo yes || echo no)"
 echo "disablesleep_now: $(pmset -g | awk '$1 ~ /^(SleepDisabled|disablesleep)$/ {print $2; found=1} END {if (!found) print 0}')"
} | tee docs/features/261212-claude-code-first/evidence/m0/fast-switch-cleanup.txt
