from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
class GoalIcons(unittest.TestCase):
    def test_icons_replace_numbered_labels(self):
        code = (ROOT/'android/app/src/main/java/org/touchhle/android/GoalSidebar.java').read_text(encoding='utf-8')
        self.assertNotIn('"目标 "', code)
        self.assertIn('canvas.drawBitmap', code)
        self.assertIn('dispatchTouchEvent', code)
    def test_original_normal_and_gold_assets_exist(self):
        for kind in range(30):
            for state in range(2):
                self.assertTrue((ROOT/f'android/app/src/main/assets/goal-ui/{kind}_{state}.png').is_file())
if __name__ == '__main__': unittest.main()
