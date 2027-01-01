"""Lossless PNG format conversion of the original iPad IPA wallpaper only."""
from pathlib import Path
import zipfile
from prepare_offline_assets import convert_icon

ROOT = Path(__file__).resolve().parents[1]
with zipfile.ZipFile(ROOT.parent / 'SPYmouseHD 1.1.1.ipa') as source:
    convert_icon(source.read('Payload/SpyMouseHD.app/res_960x640/ui/bg_pattern.png'),
                 ROOT / 'android/app/src/main/assets/side-wallpaper/bg_pattern.png')
