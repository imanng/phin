#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
EVIDENCE="$(cd "$ROOT/../../docs/features/261212-claude-code-first/evidence/m0" && pwd)"
OUT="$EVIDENCE/battery-temperature-powermetrics.txt"
echo 'This runs one powermetrics battery sample with sudo for an independent temperature cross-check.'
sudo powermetrics --samplers battery -n 1 -i 1000 >"$OUT" 2>&1 || true
cat "$OUT"
python3 - <<'PY' "$OUT" "$EVIDENCE/battery-temperature-crosscheck-analysis.txt"
import re,sys
inp,out=sys.argv[1:3]
text=open(inp,errors='replace').read()
temps=[]
for line in text.splitlines():
 if 'temperature' in line.lower() or 'battery' in line.lower():
  temps.append(line.rstrip())
summary='powermetrics battery sample captured; temperature-related lines:\n'+'\n'.join(temps[:40])
open(out,'w').write(summary+'\n')
print(summary)
PY
