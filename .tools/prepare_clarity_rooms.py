"""Extract immutable room references, never modify the source IPA."""
import hashlib
import io
import json
from pathlib import Path
import zipfile
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT.parent / 'SPYmouseHD 1.1.1.ipa'
DEST = ROOT / 'collaboration/doubao/clarity-rooms'
EXPECTED = '02b45f487425c99c8cf0aba6274b9e24a456cb7ee60cdb67d4773c7f28577f1b'

def save_exact(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        if path.read_bytes() != data:
            raise RuntimeError(f'Refusing to overwrite differing file: {path}')
    else:
        path.write_bytes(data)

def main():
    digest = hashlib.file_digest(SOURCE.open('rb'), 'sha256').hexdigest()
    assert digest == EXPECTED, 'Source IPA differs; stop before extraction'
    records = []
    with zipfile.ZipFile(SOURCE) as archive:
        for folder in ('map10', 'map11', 'map18'):
            prefix = f'Payload/SpyMouseHD.app/res_960x640/{folder}/'
            for name in sorted(archive.namelist()):
                if not name.startswith(prefix) or not name.endswith('.jpg'):
                    continue
                data = archive.read(name)
                relative = f'original/{folder}/{Path(name).name}'
                save_exact(DEST / relative, data)
                with Image.open(io.BytesIO(data)) as img:
                    width, height = img.size
                records.append(dict(source_entry=name, local_file=relative,
                    sha256=hashlib.sha256(data).hexdigest(), bytes=len(data),
                    width=width, height=height, target_width=width*2,
                    target_height=height*2, runtime_level='unverified'))
            refprefix = f'Payload/SpyMouseHD.app/res/{folder}/'
            for name in sorted(archive.namelist()):
                if name.startswith(refprefix) and name.endswith('.mbn'):
                    save_exact(DEST / 'reference' / folder / Path(name).name, archive.read(name))
    manifest = dict(source_ipa=str(SOURCE), source_sha256=digest, images=records)
    save_exact(DEST / 'manifest.json', (json.dumps(manifest, ensure_ascii=False, indent=2)+'\n').encode())
    print(json.dumps(manifest, ensure_ascii=False, indent=2))

if __name__ == '__main__':
    main()
