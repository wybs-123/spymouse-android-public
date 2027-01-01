"""Read-only pixel audit and upload fingerprint hypotheses; writes JSON only."""
import hashlib
import json
import re
from pathlib import Path
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[1]
folder = root / 'collaboration/doubao/clarity-player'
logs = list((root / 'evidence/clarity-336').glob('*log.txt'))
observed = {}
for log in logs:
    for line in log.read_text(encoding='utf-8', errors='replace').splitlines():
        m = re.search(r'texture-trace full .*?size=(\d+)x(\d+).*?format=0x1908 type=0x1401.*?sha1=([a-f0-9]{40})', line)
        if m:
            observed.setdefault((int(m[1]), int(m[2]), m[3]), set()).add(log.name)
manifest = json.loads((folder/'manifest.json').read_text(encoding='utf-8'))
assert all(hashlib.sha256((folder/'original'/e['file']).read_bytes()).hexdigest() == e['sha256'] for e in manifest['entries'])
rows = []
for name in ['idle', 'sniff']:
    src = Image.open(folder/'original'/f'player_{name}.png').convert('RGBA')
    file = folder/'output'/f'player_{name}-hd-v2.png'
    hd = Image.open(file)
    assert hd.mode == 'RGBA' and hd.size == (src.width*2,src.height*2)
    base = np.array(src.resize(hd.size, Image.Resampling.LANCZOS)).astype(np.int16)
    actual = np.array(hd).astype(np.int16)
    delta = np.abs(actual[:,:,:3]-base[:,:,:3])
    low = (actual[:,:,3] > 0) & (actual[:,:,3] < 8)
    visible = actual[:,:,3] >= 128
    matches = []
    pixels = np.array(src)
    w,h = src.size
    tw,th = 1 << (w-1).bit_length(), 1 << (h-1).bit_length()
    for alpha in ['straight','premultiplied']:
        p = pixels.copy()
        if alpha == 'premultiplied':
            p[:,:,:3] = (p[:,:,:3].astype(np.float32)*(p[:,:,3:4].astype(np.float32)/np.float32(255))).astype(np.uint8)
        for flip in [False,True]:
            q = p[::-1] if flip else p
            for x in sorted({0,tw-w}):
                for y in sorted({0,th-h}):
                    canvas = np.zeros((th,tw,4),dtype=np.uint8)
                    canvas[y:y+h,x:x+w] = q
                    digest = hashlib.sha1(canvas.tobytes()).hexdigest()
                    found = observed.get((tw,th,digest))
                    if found: matches.append(dict(alpha=alpha, flipped=flip, offset=[x,y], upload_size=[tw,th], sha1=digest, logs=sorted(found)))
    row = dict(name=name,size=hd.size,sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
        alpha_max_difference=int(np.abs(actual[:,:,3]-base[:,:,3]).max()),
        low_alpha_pixels=int(low.sum()),low_alpha_white_pixels=int(np.sum(low & (actual[:,:,:3]==255).all(axis=2))),
        low_alpha_rgb_mean=actual[:,:,:3][low].mean(axis=0).tolist(),
        low_alpha_rgb_max_difference=int(delta[low].max()),visible_rgb_mae=float(delta[visible].mean()),
        visible_changed_percent=float((delta[visible].max(axis=1)>0).mean()*100),
        matches=matches)
    assert row['alpha_max_difference'] == 0
    rows.append(row)
report=dict(entries=rows, limitations='Pixel statistics do not establish visual quality or animation consistency. No match means only tested zero-padding hypotheses failed; no guessed substitution allowed.')
(folder/'Codex-v2-audit.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print(json.dumps(report,ensure_ascii=False,indent=2))
