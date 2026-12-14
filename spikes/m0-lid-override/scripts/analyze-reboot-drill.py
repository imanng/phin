#!/usr/bin/env python3
import json, re, subprocess, sys, time
from datetime import datetime
from pathlib import Path

log_path, out_path = sys.argv[1], sys.argv[2]
status_path = sys.argv[3] if len(sys.argv) > 3 else None
text = Path(log_path).read_text(errors='replace') if Path(log_path).exists() else ''
boot_line = subprocess.check_output(['sysctl','-n','kern.boottime'], text=True).strip()
m = re.search(r'sec = (\d+)', boot_line)
boot_epoch = int(m.group(1)) if m else 0
restore_epoch = None
restore_line = ''
listener_epoch = None
listener_line = ''
launch_recovery_epoch = None
launch_recovery_line = ''
service_start_epoch = None
service_start_line = ''

def event_epoch(line):
    mm = re.match(r'(\d{4}-\d\d-\d\d) (\d\d:\d\d:\d\d)\.(\d+)', line)
    if not mm:
        return None
    dt = datetime.strptime(mm.group(1)+' '+mm.group(2), '%Y-%m-%d %H:%M:%S')
    frac = float('0.'+mm.group(3))
    return time.mktime(dt.timetuple()) + frac

for line in text.splitlines():
    epoch = event_epoch(line)
    if epoch is None:
        continue
    if service_start_epoch is None and ('PhinM0Helper[' in line or 'com.github.imanng.phin.m0spike.helper' in line):
        service_start_epoch = epoch
        service_start_line = line.rstrip()
    if 'restoration complete' in line and restore_epoch is None:
        restore_epoch = epoch
        restore_line = line.rstrip()
    if 'launch recovery complete' in line and launch_recovery_epoch is None:
        launch_recovery_epoch = epoch
        launch_recovery_line = line.rstrip()
    if 'helper listening on com.github.imanng.phin.m0spike.helper' in line and listener_epoch is None:
        listener_epoch = epoch
        listener_line = line.rstrip()

interesting = [
    'restoration complete',
    'launch recovery complete',
    'helper listening on com.github.imanng.phin.m0spike.helper',
    'journal exists',
    'restore operation failed',
]
launch_lines = [l.rstrip() for l in text.splitlines() if any(term in l for term in interesting)]
delta = (restore_epoch - boot_epoch) if restore_epoch and boot_epoch else None
service_delta = (restore_epoch - service_start_epoch) if restore_epoch and service_start_epoch else None
restored_before_listener = None
if restore_epoch is not None and listener_epoch is not None:
    restored_before_listener = restore_epoch <= listener_epoch
pmset = subprocess.run(['pmset','-g'], text=True, capture_output=True).stdout
disabled = 0
for line in pmset.splitlines():
    parts=line.split()
    if parts and parts[0] in {'SleepDisabled','disablesleep'}:
        disabled=int(parts[-1]); break
status = {}
if status_path:
    try:
        status = json.loads(Path(status_path).read_text(errors='replace'))
    except Exception:
        status = {}
if status:
    journal_present = status.get('journal', {}).get('present')
    journal_source = 'helper-status'
else:
    journal_present = None
    journal_source = 'unavailable'
passed = bool(restore_epoch is not None and restored_before_listener is True and disabled == 0 and journal_present is False)
out = {
 'boot_epoch': boot_epoch,
 'restore_epoch': restore_epoch,
 'seconds_after_boot_until_restore': delta,
 'seconds_after_helper_service_start_until_restore': service_delta,
 'restored_before_helper_listener': restored_before_listener,
 'restore_log_line': restore_line,
 'listener_log_line': listener_line,
 'launch_recovery_log_line': launch_recovery_line,
 'helper_service_start_log_line': service_start_line,
 'disablesleep_after_reboot': disabled,
 'journal_present_after_reboot': journal_present,
 'journal_present_source': journal_source,
 'helper_power_after_reboot': status.get('power'),
 'pass': passed,
 'relevant_helper_log_lines': launch_lines[-20:],
}
Path(out_path).write_text(json.dumps(out, indent=2, sort_keys=True)+'\n')
print(json.dumps(out, indent=2, sort_keys=True))
sys.exit(0 if passed else 1)
