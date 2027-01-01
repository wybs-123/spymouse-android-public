"""Summarize real replacements and fail on case-insensitive panic markers."""
from pathlib import Path
import json,re,sys
root=Path(__file__).resolve().parents[1]
path=Path(sys.argv[1]);text=path.read_text(encoding='utf-8',errors='replace')
loaded=sorted(set(re.findall(r'world-hd replaced (\S+) texture=',text)))
errors=[line for line in text.splitlines() if re.search(r'panic at|panicked|crashed|world-hd rejected|world-hd budget fallback',line,re.I)]
rows=json.loads((root/'collaboration/doubao/clarity-worlds/Codex-batch-integration.json').read_text(encoding='utf-8'))['entries']
missing=[r['path'] for r in rows if 'world-batch-hd/'+r['path'] not in loaded]
result=dict(log=str(path),loaded=loaded,batch_loaded=48-len(missing),batch_not_observed=missing,errors=errors)
print(json.dumps(result,ensure_ascii=False,indent=2))
if errors:sys.exit(1)
