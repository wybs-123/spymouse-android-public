"""Read-only IPA inspection; emits metadata, never modifies images or the IPA."""
import hashlib
import json
import sys
import zipfile
from pathlib import Path
from PIL import Image
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'spymousehd-ipa-android/src'))
from brd_data import decode_brd, _Reader
out = root / 'collaboration/doubao/clarity-player'
ipa = root.parent / 'SPYmouseHD 1.1.1.ipa'
expected = '02b45f487425c99c8cf0aba6274b9e24a456cb7ee60cdb67d4773c7f28577f1b'
assert hashlib.sha256(ipa.read_bytes()).hexdigest() == expected
records = []
def serialize(node):
    return dict(name=node.name, values=node.values, children=[serialize(c) for c in node.children])
with zipfile.ZipFile(ipa) as archive:
    for name in ['player_idle', 'player_sniff', 'player_run']:
        entry = 'Payload/SpyMouseHD.app/res_960x640/sprites/' + name + '.png'
        local = out / 'original' / (name + '.png')
        assert local.read_bytes() == archive.read(entry)
        with Image.open(local) as im:
            records.append(dict(file=local.name, source=entry, sha256=hashlib.sha256(local.read_bytes()).hexdigest(), size=im.size,
                target_size=[v*2 for v in im.size], mode=im.mode,
                role='reference_only_pending_runtime_layout' if name == 'player_run' else 'redraw_pilot',
                grid_cell_pixels=74, grid=[im.width//74, im.height//74],
                note='Grid is asset layout, not playback order. Original alpha=0 RGB is not background.'))
    for name in ['idle', 'player_sniff']:
        entry = 'Payload/SpyMouseHD.app/res/anim_sequences/' + name + '.xml.brd'
        node = _Reader(decode_brd(archive.read(entry))).chunk(2)
        result = dict(source=entry, sha256=hashlib.sha256(archive.read(entry)).hexdigest(), decoded=serialize(node))
        (out / 'reference' / (name + '-sequence.json')).write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding='utf-8')
        animation = node.children[0]
        print(name, animation.values, [(s.values, len(s.children)) for s in animation.children])
(out / 'manifest.json').write_text(json.dumps(dict(ipa_sha256=expected, entries=records), ensure_ascii=False, indent=2), encoding='utf-8')
print('Verified three byte-identical original IPA textures; decoded two original animation records.')
