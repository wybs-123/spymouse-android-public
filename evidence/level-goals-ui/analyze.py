"""Read-only original iPad goal UI/resource investigation; no game patches."""
from pathlib import Path
import hashlib
import json
import re
import struct
import sys
import zipfile

sys.stdout.reconfigure(encoding='utf-8')
ROOT = Path(__file__).resolve().parents[2]
OUT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / '.tools/unlock-validation'))
sys.path.insert(0, str(ROOT.parent / 'spymousehd-ipa-android'))
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB
from PIL import Image
from src.gui_layout import decode_pfile, _GuiReader, _PFILE_KEY
from src.ipa_assets import _decode_png_rgba

def read_goal_record(data, offset):
    r = _GuiReader(data); r.offset = offset
    result = {'offset': offset, 'type': r.uint32(), 'id': hex(r.uint32()),
              'name': r.string(), 'image': r.string(), 'position': r.vector2(),
              'alternatePosition': r.vector2(), 'size': r.vector2(),
              'alternateSize': r.vector2(), 'sizeToImage': r.boolean(),
              'colour': r.colour(), 'blendMode': r.uint32(), 'rawEnabled': r.boolean(),
              'rawAlignChildren': r.boolean(), 'alignment': r.uint32(),
              'layoutFlag': r.boolean(), 'layoutOffset': r.vector2(),
              'overImage': r.string(), 'childrenCount': r.uint32()}
    result['recordBytes'] = r.offset - offset
    assert result['type'] == 107 and result['childrenCount'] == 0
    return result

with zipfile.ZipFile(ROOT.parent / 'SPYmouseHD 1.1.1.ipa') as z:
    data = z.read('Payload/SpyMouseHD.app/SpyMouseHD')
    assert hashlib.sha256(data).hexdigest() == '7509da00e521c96b86f8f8ca901157bbf6a2e832d8390ba1ec066a36eca2c90d'
    def cstring(address):
        return data[address-0x1000:].split(b'\0',1)[0].decode()
    table = []
    for kind in range(31):
        pair = struct.unpack_from('<II', data, 0x5f1c30-0x1000+kind*8)
        table.append({'type': kind, 'states': [cstring(a) if a else None for a in pair]})
    guis, skipped = [], []
    for entry in z.namelist():
        if not entry.endswith('.gui'): continue
        raw = z.read(entry)
        if raw[:4] == bytes.fromhex('29a3ffff'):
            decoded = decode_pfile(raw)
        elif raw[:4] == bytes.fromhex('00101c0f'):
            decoded = raw
        else:
            decoded = bytes(b ^ _PFILE_KEY[i % len(_PFILE_KEY)] for i,b in enumerate(raw))
            if decoded[:4] != bytes.fromhex('00101c0f'):
                skipped.append({'entry':entry,'header':raw[:16].hex()}); continue
        matches = []
        for index in range(3):
            needle = struct.pack('>II', 107, 0x09777fe7+index)
            offset = decoded.find(needle)
            if offset != -1: matches.append(read_goal_record(decoded, offset))
        if matches: guis.append({'entry':entry,'goalItems':matches})
    images=[]
    for resource in ['ui/goals/star_time.png','ui/goals/star_time_gold.png',
                     'ui/goals/star_catspot.png','ui/goals/star_path.png',
                     'ui/checkbox_checked.png']:
        entry = 'Payload/SpyMouseHD.app/res_960x640/' + resource
        raw = z.read(entry)
        w,h,pixels = _decode_png_rgba(raw)
        name = Path(resource).name
        Image.frombytes('RGBA',(w,h),bytes(pixels)).save(OUT/name)
        images.append({'entry':entry,'size':[w,h],'sha256':hashlib.sha256(raw).hexdigest()})
    report={'sourceExecutableSha256':hashlib.sha256(data).hexdigest(),
            'goalStateImageTable':'0x5f1c30 (31 pairs, status 0/1 only)',
            'table':table,'guis':guis,'unparsedGuis':skipped,'images':images}
    (OUT/'resources.json').write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
    print(json.dumps(report,ensure_ascii=False,indent=2))

symbols = {int(m[1],16):m[2] for line in (ROOT/'evidence/all-levels/ipad-symbols.txt').read_text().splitlines()
           if (m:=re.match(r'([0-9a-f]+) [tT] (.*)',line))}
lines=[]
for start,end in [(0x14d1c8,0x14d3d0),(0x22727c,0x2272f8),(0x227330,0x2274b4),
                  (0x1febfc,0x1fec18),(0x1d73f8,0x1d7428),(0x1d85dc,0x1d86b4),
                  (0x1eb812,0x1eb856)]:
    lines.append(f'\nRANGE {start:08x}:{end:08x}')
    for i in Cs(CS_ARCH_ARM,CS_MODE_THUMB).disasm(data[start-0x1000:end-0x1000],start):
        if i.address in symbols: lines.append('\n'+symbols[i.address])
        annotation=''
        if i.mnemonic in ('bl','blx','b.w') and i.op_str.startswith('#'):
            annotation=symbols.get(int(i.op_str[1:],16),'')
        lines.append(f'{i.address:08x} {i.bytes.hex():10} {i.mnemonic:8} {i.op_str:30} {annotation}')
(OUT/'original-goal-ui-disassembly.txt').write_text('\n'.join(lines),encoding='utf-8')
