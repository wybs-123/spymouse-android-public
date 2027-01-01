"""Read-only asset fingerprint index. Does not rewrite PNGs or the IPA.

Pixel fingerprints are candidates, not proof of the stb/CgBI upload path.
Runtime conversion or padding may require additional evidence.
"""
import hashlib
import json
from pathlib import Path
import zipfile
import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[1]
assets = root / 'collaboration/doubao/clarity-worlds'
ipa = root.parent / 'SPYmouseHD 1.1.1.ipa'
expected_ipa = '02b45f487425c99c8cf0aba6274b9e24a456cb7ee60cdb67d4773c7f28577f1b'
if hashlib.sha256(ipa.read_bytes()).hexdigest() != expected_ipa:
    raise ValueError('Original IPA identity mismatch')
rows = []
with zipfile.ZipFile(ipa) as archive:
    for entry in json.loads((assets / 'manifest.json').read_text(encoding='utf-8')):
        rel = entry['path']
        original = assets / 'original' / rel
        candidate = assets / 'output-v3' / rel
        source_hash = hashlib.sha256(archive.read(entry['source'])).hexdigest()
        if source_hash != entry['source_sha256']:
            raise ValueError('IPA entry mismatch: ' + rel)
        if hashlib.sha256(original.read_bytes()).hexdigest() != entry['decoded_sha256']:
            raise ValueError('Decoded original changed: ' + rel)
        with Image.open(original) as im, Image.open(candidate) as hd:
            rgba = np.array(im.convert('RGBA'))
            # Candidate approximation of Image::from_bytes' float premultiplication.
            premult = rgba.copy()
            alpha = rgba[:, :, 3:4].astype(np.float32) / np.float32(255)
            premult[:, :, :3] = (rgba[:, :, :3].astype(np.float32) * alpha).astype(np.uint8)
            fingerprints = {}
            for label, pixels in [('straight', rgba), ('premultiplied', premult), ('rgb', rgba[:, :, :3])]:
                for orientation, values in [('top_down', pixels), ('bottom_up', pixels[::-1])]:
                    fingerprints[label + '_' + orientation] = hashlib.sha1(values.tobytes()).hexdigest()
            scale = 1 if entry['role'] == 'preserve_mask' else 2
            if hd.size != (im.width * scale, im.height * scale) or hd.mode != 'RGBA':
                raise ValueError('Candidate dimensions/mode mismatch: ' + rel)
            rows.append(dict(path=rel, source_sha256=source_hash,
                             candidate_sha256=hashlib.sha256(candidate.read_bytes()).hexdigest(),
                             logical_size=im.size, physical_size=hd.size,
                             replace=scale != 1, candidate_upload_sha1=fingerprints))
result = dict(source_ipa_sha256=expected_ipa, variant='output-v3',
              note='No runtime match established. SHA1 is diagnostic only, not replacement authorization.',
              entries=rows)
out = assets / 'Codex-texture-index-v3.json'
out.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding='utf-8')
print(f'Validated {len(rows)} IPA sources; indexed {sum(r["replace"] for r in rows)} HD candidates and 7 unchanged masks.')
