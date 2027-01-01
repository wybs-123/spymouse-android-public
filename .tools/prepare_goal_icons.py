"""Decode original iPad goal images, mapped by the original executable table."""
from pathlib import Path
import sys, zipfile, json, hashlib
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/'evidence/level-timer'))
import test_original_timer as original
from prepare_offline_assets import convert_icon

def prepare():
    cpu = original.machine()
    manifest = []
    with zipfile.ZipFile(original.SOURCE) as archive:
        for kind in range(30):
            for state in range(2):
                ptr = original.read_word(cpu, 0x5f1c30 + kind*8 + state*4)
                path = bytes(cpu.mem_read(ptr, 128)).split(b'\0')[0].decode('ascii')
                candidates = ['Payload/SpyMouseHD.app/'+prefix+'/'+path for prefix in
                              ('res_1024x768', 'res_960x640', 'res')]
                entry = next((p for p in candidates if p in archive.namelist()), None)
                if entry is None: raise RuntimeError('Original image missing: '+path)
                data = archive.read(entry)
                target = ROOT/f'android/app/src/main/assets/goal-ui/{kind}_{state}.png'
                convert_icon(data, target)
                manifest.append(dict(kind=kind, state=state, entry=entry,
                                     source_sha256=hashlib.sha256(data).hexdigest()))
    (ROOT/'evidence/all-levels/goal-icon-sources.json').write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2), encoding='utf-8')

if __name__ == '__main__': prepare()
