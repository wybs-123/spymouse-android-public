"""Offline HD integration checks; not a substitute for scene playback."""
import importlib.util
import json
import hashlib
from pathlib import Path
import unittest
import numpy as np
from PIL import Image

ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('batch',ROOT/'.tools/stage_world_hd_batch.py')
batch=importlib.util.module_from_spec(spec); spec.loader.exec_module(batch)

class Batch(unittest.TestCase):
    def test_known_pilot_layout_is_identical(self):
        for name, expected in [('world06_map01','dbee58d81d0e0af954f0e24578b0321d09862de8'),
                               ('world06_map03','07b47836d540f64ffcb8ee7e6939a3025a7e6428'),
                               ('world06_map03_hasendpath','86bf953dd72ad066dcf9c63667f07f4e2e75f62a')]:
            with Image.open(batch.BASE/f'original/world/world06/{name}.png') as im:
                self.assertEqual(batch.fingerprint(np.array(im.convert('RGBA')),3),(1024,1024,expected))
    def test_all_deliveries_have_staged_bytes(self):
        report=json.loads((batch.BASE/'Codex-batch-integration.json').read_text(encoding='utf-8'))
        self.assertEqual(report['files'],48)
        self.assertEqual(len(list(batch.DEST.rglob('*.png'))),48)
        for r in report['entries']:
            self.assertEqual(hashlib.sha256((batch.DEST/r['path']).read_bytes()).hexdigest(),r['sha256'])
    def test_masks_not_staged(self):
        self.assertFalse(list(batch.DEST.rglob('alpha_gradient.png')))
    def test_no_discarded_button_packaged(self):
        for n in ('btn_play','btn_play_over','btn_back','btn_back_over'):
            self.assertFalse((ROOT/f'.tools/clarity-assets/clarity-preview/{n}-hd.png').exists())
            self.assertTrue((ROOT/f'.tools/clarity-assets/clarity-preview/{n}-hd-v3.png').exists())

if __name__=='__main__': unittest.main()
