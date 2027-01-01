"""Read-only investigation of the user's original iPad font/timer HUD resources."""
from pathlib import Path
import hashlib
import io
import json
import re
import struct
import sys
import zipfile

sys.stdout.reconfigure(encoding='utf-8')

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / '.tools/unlock-validation'))
sys.path.insert(0, str(ROOT.parent / 'spymousehd-ipa-android'))
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB
from fontTools.ttLib import TTFont
from PIL import Image
from src.ipa_assets import _decode_png_rgba

OUT = Path(__file__).resolve().parent
IPA = ROOT.parent / 'SPYmouseHD 1.1.1.ipa'
with zipfile.ZipFile(IPA) as archive:
    data = archive.read('Payload/SpyMouseHD.app/SpyMouseHD')
    assert hashlib.sha256(data).hexdigest() == '7509da00e521c96b86f8f8ca901157bbf6a2e832d8390ba1ec066a36eca2c90d'
    fonts = []
    for name in archive.namelist():
        if name.lower().endswith(('.ttf', '.otf')):
            source = archive.read(name)
            font = TTFont(io.BytesIO(source))
            fonts.append({
                'entry': name, 'sha256': hashlib.sha256(source).hexdigest(),
                'names': sorted({n.toUnicode() for n in font['name'].names if n.nameID in (1, 2, 6)}),
                'timerGlyphs': {ch: font.getBestCmap().get(ord(ch)) for ch in '0123456789:.'},
            })
    entry = 'Payload/SpyMouseHD.app/res_960x640/hud/hud_score_bonus.png'
    source = archive.read(entry)
    width, height, pixels = _decode_png_rgba(source)
    Image.frombytes('RGBA', (width, height), bytes(pixels)).save(OUT / 'original-timer-backing.png')
    backing = {'entry': entry, 'sha256': hashlib.sha256(source).hexdigest(), 'width': width, 'height': height}

# This image is the unencrypted thin ARM slice; verify segment mapping before
# translating the code addresses to file offsets.
cmd_count = struct.unpack_from('<I', data, 16)[0]
pos = 28
segments = []
for _ in range(cmd_count):
    cmd, size = struct.unpack_from('<II', data, pos)
    if cmd == 1:
        name = data[pos+8:pos+24].rstrip(b'\0').decode()
        vmaddr, vmsize, fileoff, filesize = struct.unpack_from('<IIII', data, pos+24)
        segments.append(dict(name=name, vmaddr=vmaddr, vmsize=vmsize, fileoff=fileoff, filesize=filesize))
    pos += size

def file_offset(address):
    for seg in segments:
        if seg['vmaddr'] <= address < seg['vmaddr'] + seg['filesize']:
            return address - seg['vmaddr'] + seg['fileoff']
    raise ValueError(hex(address))

def cstring(address):
    return data[file_offset(address):].split(b'\0', 1)[0].decode()

def wide_string(address):
    start = file_offset(address)
    chars = []
    while (cp := struct.unpack_from('<I', data, start)[0]):
        chars.append(chr(cp)); start += 4
    return ''.join(chars)

symbol_lines = (ROOT / 'evidence/all-levels/ipad-symbols.txt').read_text().splitlines()
symbols = {int(m[1],16):m[2] for line in symbol_lines if (m:=re.match(r'([0-9a-f]+) [tT] (.*)', line))}
ranges = [(0x105758,0x1057a4), (0xfd0ac,0xfd234), (0xf7360,0xf73ac),
          (0xfe196,0xfe3ac), (0xfe43a,0xfe51e), (0x184174,0x1842a2),
          (0x21cdf8,0x21cea0)]
disassembly = []
for start, end in ranges:
    disassembly.append(f'\nRANGE {start:08x}:{end:08x}')
    for insn in Cs(CS_ARCH_ARM, CS_MODE_THUMB).disasm(data[file_offset(start):file_offset(end)], start):
        if insn.address in symbols:
            disassembly.append('\n' + symbols[insn.address])
        annotation = ''
        if insn.mnemonic in ('bl', 'blx', 'b.w') and insn.op_str.startswith('#'):
            annotation = symbols.get(int(insn.op_str[1:], 16), '')
        disassembly.append(f'{insn.address:08x} {insn.bytes.hex():10} {insn.mnemonic:8} {insn.op_str:32} {annotation}')
(OUT / 'original-timer-disassembly.txt').write_text('\n'.join(disassembly), encoding='utf-8')

report = {
    'sourceIpa': str(IPA), 'executableSha256': hashlib.sha256(data).hexdigest(),
    'segments': segments, 'fontResources': fonts, 'timerBacking': backing,
    'gate': {'address': '0x000fe19e', 'bytes': data[file_offset(0xfe19e):file_offset(0xfe19e)+4].hex(),
             'original': 'beq.w 0xfe37a', 'flag': 'ObjController::s_pGame->byte[6]'},
    'fontPathsFromLoadFonts': {
        'JapaneseId6': cstring(0x1841a4+0x33b068),
        'ChineseId7': cstring(0x1841bc+0x33b05f),
        'KoreanId8': cstring(0x1841cc+0x33b05f),
        'Default': cstring(0x1841dc+0x33b069),
    },
    'nativeTimeFormat': wide_string(0x21ce3e+0x309c16),
    'fontId': '*0x005fbee4 (_g_pFont[0]), same as normal score HUD',
    'fontSize': '14.0 * _g_LevelState.scale (+0x60); original small font',
    'renderAbi': 'r0=ManagerFont*, r1=fontID, r2=UTF-32 string*, r3=x(float bits), stack[0]=y(float bits), stack[4]=alignment, stack[8]=scale(float bits)',
}
(OUT / 'resources.json').write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding='utf-8')
print(json.dumps(report, ensure_ascii=False, indent=2))
