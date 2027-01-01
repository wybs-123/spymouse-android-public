"""Translation boundaries and derived package invariants, not device acceptance."""
import unittest
import zipfile
from prepare_level_names import ROOT, ENTRY, original_and_translation

class Titles(unittest.TestCase):
    def test_only_untranslated_title_rows_change(self):
        original, translated = original_and_translation()
        a=original.decode('utf-16').splitlines(keepends=True)
        b=translated.decode('utf-16').splitlines(keepends=True)
        self.assertEqual(len(a),len(b))
        for i,(old,new) in enumerate(zip(a,b)):
            if i not in range(926,1030) and i!=1878:
                self.assertEqual(old,new)
            if any('\u4e00'<=c<='\u9fff' for c in old):
                self.assertEqual(old,new)
        self.assertEqual(b[926].strip(),'奶酪！')
        self.assertEqual(b[938].strip(),'粉碎危机')
        self.assertEqual(b[1016],b[1878])
        self.assertTrue(translated.startswith(b'\xff\xfe'))
    def test_derived_ipa_and_glyph_coverage(self):
        from fontTools.ttLib import TTFont
        _,translated=original_and_translation()
        with zipfile.ZipFile(ROOT/'.tools/all-levels-assets/all-levels/iPad.ipa') as z:
            self.assertEqual(z.read(ENTRY),translated)
        font=TTFont(ROOT/'touchHLE_fonts/NotoSansCJKsc-Regular.otf')
        cmap=font.getBestCmap()
        for line in (ROOT/'.tools/level_names_zh.tsv').read_text(encoding='utf-8').splitlines():
            for c in line.split('\t')[1]:
                self.assertIn(ord(c),cmap,c)
if __name__=='__main__':unittest.main()
