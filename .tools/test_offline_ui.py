"""Contract guards, supplemented by native-byte tests and device regression."""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
class OfflineTests(unittest.TestCase):
    def test_status_hidden_before_first_render(self):
        self.assertIn('origin_init_original',(ROOT/'src/spymouse_offline.rs').read_text())
    def test_punctuation_outlines(self):
        import subprocess,re
        for weight in ['Regular','Bold']:
            r=subprocess.run([str(ROOT/'.tools/rusttype-font-check.exe'),str(ROOT/f'touchHLE_fonts/NotoSansCJKsc-{weight}.otf'),'，。！？：；、“”‘’·'],capture_output=True,text=True)
            self.assertEqual(r.returncode,0)
            self.assertEqual(len(r.stdout.splitlines()),12)
            self.assertNotIn('bounds=None',r.stdout)
    def test_help_routing(self):
        p=ROOT/'src/spymouse_offline.rs'
        self.assertTrue(p.exists(), 'Missing scoped offline help integration')
        s=p.read_text(encoding='utf-8')
        for value in ['0x1eaa1c','0x0d4a68d0','help_original','event == 0','bundle_identifier()']:
            self.assertIn(value,s)
    def test_secret_gate(self):
        self.assertIn('0x1621f4',(ROOT/'.tools/build_all_levels_ipa.py').read_text())
    def test_icon_identity(self):
        s=(ROOT/'android/app/build.gradle.kts').read_text()
        self.assertIn('@mipmap/spymouse',s)
    def test_font_has_no_sparse_format4(self):
        from fontTools.ttLib import TTFont
        import struct
        for weight in ['Regular','Bold']:
            f=TTFont(ROOT/f'touchHLE_fonts/NotoSansCJKsc-{weight}.otf')
            raw=f.getTableData('cmap')
            for table in range(struct.unpack_from('>H',raw,2)[0]):
                off=struct.unpack_from('>I',raw,8+table*8)[0]
                if struct.unpack_from('>H',raw,off)[0]!=4: continue
                n=struct.unpack_from('>H',raw,off+6)[0]//2
                self.assertFalse(any(struct.unpack_from('>'+str(n)+'H',raw,off+16+6*n)),
                    'Original glyphForChar returns zero for every idRangeOffset != 0')
if __name__=='__main__': unittest.main()
