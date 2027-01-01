"""Copy the original iPad Latin/digit typeface without changing its bytes."""
from pathlib import Path
import hashlib
import zipfile
root = Path(__file__).resolve().parents[1]
with zipfile.ZipFile(root.parent / 'SPYmouseHD 1.1.1.ipa') as archive:
    data = archive.read('Payload/SpyMouseHD.app/res/fonts/SPYmouse_efigs.ttf')
target = root / 'android/app/src/main/assets/goal-ui/SPYmouse_efigs.ttf'
target.parent.mkdir(parents=True, exist_ok=True)
target.write_bytes(data)
print('Original iPad font SHA256:', hashlib.sha256(data).hexdigest())
