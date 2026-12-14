#!/usr/bin/env python3
import json, re, sys
if len(sys.argv) != 3:
    print('usage: analyze-slice01.py APPLY_RELEASE.json OUT.txt', file=sys.stderr)
    raise SystemExit(2)
with open(sys.argv[1], encoding='utf-8') as f:
    d = json.load(f)
def disablesleep(text):
    match = re.search(r'^\s*(?:disablesleep|sleepdisabled)\s+(\d+)', text or '', re.M | re.I)
    return int(match.group(1)) if match else 0
during = d.get('during') or {}
attrs = during.get('journal_file_attributes') or {}
dirattrs = during.get('journal_directory_attributes') or {}
checks = {
    'acquire_ok': bool((d.get('acquire') or {}).get('ok')),
    'release_ok': bool((d.get('release') or {}).get('ok')),
    'pmset_disablesleep_before': disablesleep(d.get('pmset_g_before')),
    'pmset_disablesleep_during': disablesleep(d.get('pmset_g_during')),
    'pmset_disablesleep_after': disablesleep(d.get('pmset_g_after')),
    'helper_readback_during_disablesleep': (((d.get('acquire') or {}).get('readback') or {}).get('disablesleep')),
    'journal_owner_account_id': attrs.get('owner_account_id'),
    'journal_permissions_octal': attrs.get('posix_permissions_octal'),
    'journal_directory_owner_account_id': dirattrs.get('owner_account_id'),
    'journal_directory_permissions_octal': dirattrs.get('posix_permissions_octal'),
}
checks['pass'] = (
    checks['acquire_ok'] and checks['release_ok'] and
    checks['pmset_disablesleep_before'] == 0 and
    checks['pmset_disablesleep_during'] == 1 and
    checks['pmset_disablesleep_after'] == 0 and
    checks['helper_readback_during_disablesleep'] == 1 and
    checks['journal_owner_account_id'] == 0 and
    checks['journal_directory_owner_account_id'] == 0
)
with open(sys.argv[2], 'w', encoding='utf-8') as f:
    for key, value in checks.items():
        f.write(f'{key}: {value}\n')
