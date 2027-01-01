"""Read-only delivery checks. No image exports or runtime replacement."""
import hashlib
import json
from pathlib import Path
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ROOMS = ROOT / 'collaboration/doubao/clarity-rooms'
EXPECTED = {
    'map10/map-hd.png': 'eaea6f12099677ae7b0c8724ad58ace54415a80c3af8b878401630614c72773c',
    'map11/map-hd.png': '3dd6a3d00d2f97be092d3a1130025dbf452aea5441cc67d607980ec493bd88f4',
    'map18/map-hd.png': '2b4555b84e071a1ae38902a2909aa7a38f7df27ee96b652232e489d7c7bb1e20',
    'map18/map18_1-hd.png': '913a90031bf6dba81e6e810fbfa6b502cfcea1bee501910317cc43e1d3da03dd',
    'map10/clarity-only.png': '1cef9e40b4ebf88232214fd2d2304ff830d899e0479c0333ea11abe2939eba01',
}
RECTS = {
    'map10/map-hd.png': [(330,310,810,560),(660,430,720,560)],
    'map11/map-hd.png': [(440,250,520,360),(600,420,720,520),(280,480,360,560)],
    'map18/map-hd.png': [(415,140,540,250)],
    'map18/map18_1-hd.png': [],
}

def max_difference(a, b):
    return int(np.abs(a.astype(np.int16)-b.astype(np.int16)).max())

def main():
    source = json.loads((ROOMS / 'manifest.json').read_text(encoding='utf-8'))
    for row in source['images']:
        assert hashlib.sha256((ROOMS/row['local_file']).read_bytes()).hexdigest() == row['sha256']
    records = []
    for rel, digest in EXPECTED.items():
        path = ROOMS / 'output-v2' / rel
        data = path.read_bytes()
        assert hashlib.sha256(data).hexdigest() == digest, rel
        with Image.open(path) as im:
            assert im.size == (2048,1536) and im.mode == 'RGB', rel
            hd = np.array(im)
        original_name = 'map18_1.jpg' if 'map18_1-' in rel else 'map.jpg'
        original = ROOMS / 'original' / Path(rel).parent / original_name
        with Image.open(original) as im:
            baseline = np.array(im.resize((2048,1536), Image.Resampling.LANCZOS))
        rects = RECTS.get(rel, RECTS['map10/map-hd.png'])
        protected = []
        for x0,y0,x1,y1 in rects:
            delta = max_difference(hd[y0*2:y1*2,x0*2:x1*2], baseline[y0*2:y1*2,x0*2:x1*2])
            assert delta == 0, (rel, (x0,y0,x1,y1), delta)
            protected.append(delta)
        assert max_difference(hd,baseline) <= 18, rel
        records.append(dict(file=rel, bytes=len(data), sha256=digest,
                            protected_rect_max_diff=protected,
                            max_diff_to_baseline=max_difference(hd,baseline)))
    print(json.dumps(dict(checks='passed', images=records,
          main_bytes=sum(r['bytes'] for r in records if 'clarity-only' not in r['file']),
          scope='Hashes, dimensions, modes, declared protection rectangles, global delta bound. Not collision, seam, visual quality or runtime proof.'), indent=2))

if __name__ == '__main__':
    main()
