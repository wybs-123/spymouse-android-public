"""Independent read-only pixel inventory; no image rewriting or visual approval."""
import json
import argparse
from pathlib import Path
from collections import defaultdict
from PIL import Image
import numpy as np
root=Path(__file__).resolve().parents[1]/'collaboration/doubao/clarity-worlds'
parser=argparse.ArgumentParser()
parser.add_argument('--output-dir', default='output', choices=['output','output-v2','output-v3'])
args=parser.parse_args()
candidate=root/args.output_dir
manifest=json.loads((root/'manifest.json').read_text(encoding='utf-8'))
expected={r['path'] for r in manifest}
actual={str(p.relative_to(candidate)).replace('\\','/') for p in candidate.rglob('*.png')}
errors=[]; memory=defaultdict(int); masks=0; rows=[]
for r in manifest:
    rel=r['path']; src=root/'original'/rel; dst=candidate/rel
    if not dst.exists(): errors.append('missing '+rel); continue
    with Image.open(src) as a, Image.open(dst) as b:
        is_mask=r['role']=='preserve_mask'; scale=1 if is_mask else 2
        if b.size!=(a.width*scale,a.height*scale) or b.mode!='RGBA': errors.append('dimensions/mode '+rel)
        if is_mask:
            if src.read_bytes()!=dst.read_bytes(): errors.append('mask changed '+rel)
            else: masks+=1
        group=rel.split('/')[1]
        memory[group]+=b.width*b.height*4
        rows.append(dict(path=rel,size=b.size,decoded_bytes=b.width*b.height*4))
thumb_checks=[]
if args.output_dir=='output-v3':
    for rel in [f'ui/world_select/world_0{i}.png' for i in range(1,9)]+['ui/world_select/world_challenges.png']:
        with Image.open(root/'original'/rel) as a, Image.open(candidate/rel) as b:
            reference=np.array(a.convert('RGBA').resize(b.size,Image.Resampling.LANCZOS))
            diff=int(np.any(reference!=np.array(b),axis=2).sum())
            thumb_checks.append(dict(path=rel,different_from_lanczos_pixels=diff))
            if diff: errors.append('thumbnail not original Lanczos '+rel)
states=[]
for n in ('02','03'):
    base=f'world/world06/world06_map{n}'
    a=np.array(Image.open(candidate/(base+'.png')))
    b=np.array(Image.open(candidate/(base+'_hasendpath.png')))
    diff=np.any(a!=b,axis=2); ys,xs=np.where(diff)
    states.append(dict(map=n,differing_pixels=int(diff.sum()),alpha_equal=bool(np.array_equal(a[:,:,3],b[:,:,3])),bbox=[int(xs.min()),int(ys.min()),int(xs.max()+1),int(ys.max()+1)] if len(xs) else None))
result=dict(count=len(actual),missing=sorted(expected-actual),extra=sorted(actual-expected),errors=errors,unchanged_masks=masks,thumbnail_checks=thumb_checks,
            decoded_mib_by_group={k:round(v/1048576,3) for k,v in memory.items()},total_decoded_mib=round(sum(memory.values())/1048576,3),state_pairs=states,
            limitations='No UV, actual GPU memory, animation metadata or device verification; alpha agreement does not establish internal geometry agreement.')
report='Codex-audit'+args.output_dir.removeprefix('output')+'.json'
(root/report).write_text(json.dumps(result,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(result,ensure_ascii=False,indent=2))
