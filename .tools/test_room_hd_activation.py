"""Room pilot activation guards; device rendering is a separate gate."""
from pathlib import Path
import hashlib, re, unittest
ROOT=Path(__file__).resolve().parents[1]

class RoomPilot(unittest.TestCase):
    def test_independent_test_only_activation(self):
        java=(ROOT/'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        self.assertIn('boolean releaseHd = BuildConfig.SPY_MOUSE_BUNDLED && !BuildConfig.SPY_MOUSE_ALL_LEVELS;',java)
        self.assertRegex(java,r'boolean roomHd = releaseHd \|\| \(BuildConfig.SPY_MOUSE_ALL_LEVELS\s*&& new File\(base, "enable-room-hd"\).isFile\(\)\);')
        self.assertIn('(roomHd ? " --spymouse-room-hd" : "")',java)

    def test_only_verified_room_packaged(self):
        assets=ROOT/'android/app/src/main/assets/room-hd'
        self.assertEqual(sorted(p.name for p in assets.iterdir()),
            ['map10-hd-v2.png','map11-hd-v2.png','map18-hd-v2.png','map18_1-hd-v2.png'])
        self.assertEqual(hashlib.sha256((assets/'map10-hd-v2.png').read_bytes()).hexdigest(),
            'eaea6f12099677ae7b0c8724ad58ace54415a80c3af8b878401630614c72773c')
        code=(ROOT/'src/world_hd.rs').read_text(encoding='utf-8')
        self.assertIn('224d0ae2fbb2dc9ad94490edf08b7c38c26b8a7e',code)
        self.assertEqual(code.count('"room-hd/'),4)
        self.assertIn('cache: crate::world_hd_cache::Cache',code, 'Decoded room cache must be byte bounded')
        for name, digest in {
            'map11':'3dd6a3d00d2f97be092d3a1130025dbf452aea5441cc67d607980ec493bd88f4',
            'map18':'2b4555b84e071a1ae38902a2909aa7a38f7df27ee96b652232e489d7c7bb1e20',
            'map18_1':'913a90031bf6dba81e6e810fbfa6b502cfcea1bee501910317cc43e1d3da03dd',
        }.items():
            self.assertEqual(hashlib.sha256((assets/f'{name}-hd-v2.png').read_bytes()).hexdigest(),digest)

if __name__=='__main__': unittest.main()
