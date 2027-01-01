"""Read-only iPad extraction and inventory for the all-world art review."""
from pathlib import Path
import hashlib
import json
import zipfile
from PIL import Image
from prepare_offline_assets import convert_icon

root=Path(__file__).resolve().parents[1]
out=root/'collaboration/doubao/clarity-worlds'
prefix='Payload/SpyMouseHD.app/res_960x640/'
records=[]
with zipfile.ZipFile(root.parent/'SPYmouseHD 1.1.1.ipa') as z:
    for name in z.namelist():
        if not name.startswith(prefix) or not name.endswith('.png'): continue
        relative=name[len(prefix):]
        if not (relative.startswith(('world/','ui/world_select/')) or relative=='ui/map_nodes.png'): continue
        dest=out/'original'/relative
        if not dest.exists(): convert_icon(z.read(name),dest)
        im=Image.open(dest)
        role='review'
        if '/alpha_gradient' in relative: role='preserve_mask'
        elif '/aliveness/' in relative: role='review_animation_layout'
        elif '_map' in relative: role='map_tile'
        records.append(dict(path=relative,source=name,width=im.width,height=im.height,mode=im.mode,role=role,
                            source_sha256=hashlib.sha256(z.read(name)).hexdigest(),
                            decoded_sha256=hashlib.sha256(dest.read_bytes()).hexdigest(),
                            target_width=im.width*2,target_height=im.height*2))
out.mkdir(parents=True,exist_ok=True)
(out/'manifest.json').write_text(json.dumps(records,ensure_ascii=False,indent=2),encoding='utf-8')
print('Inventory:',len(records),'images; map tiles:',sum(r['role']=='map_tile' for r in records))
