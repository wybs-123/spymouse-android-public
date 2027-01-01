from pathlib import Path
import zipfile
from prepare_offline_assets import convert_icon
ROOT = Path(__file__).resolve().parents[1]
with zipfile.ZipFile(ROOT.parent / 'SPYmouseHD 1.1.1.ipa') as source:
    for name in ['popup_pause_2', 'btn_play', 'btn_play_over', 'btn_back', 'btn_back_over', 'map_nodes', 'pause_dashed_line']:
        convert_icon(source.read('Payload/SpyMouseHD.app/res_960x640/ui/' + name + '.png'),
                     ROOT / ('android/app/src/main/assets/goal-preview/' + name + '.png'))
