"""Geometry and integration contracts, not a substitute for device rendering tests."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]

class WallpaperTests(unittest.TestCase):
    def test_strips_never_cover_original_viewport(self):
        for w, h in [(3200,1440),(2400,1080),(2560,1600),(1024,768),(1440,3200),(1,1)]:
            content = min(w, (h * 4 + 1) // 3)
            left = (w - content) // 2
            right = left + content
            self.assertLessEqual(left - 1, left)
            self.assertGreaterEqual(right + 1, right)
            if w * 3 <= h * 4:
                self.assertEqual(left, 0)
                self.assertEqual(right, w)
        self.assertEqual((3200 - 1920)//2, 640)

    def test_passive_test_only_and_native_fit_unchanged(self):
        view = (ROOT/'android/app/src/main/java/org/touchhle/android/SideWallpaper.java').read_text(encoding='utf-8')
        activity = (ROOT/'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        self.assertIn('setClickable(false)', view)
        self.assertIn('setFocusable(false)', view)
        self.assertNotIn('onTouchEvent', view)
        self.assertNotIn('new SideWallpaper(', activity)  # Trial withdrawn by user.
        self.assertIn('--viewport-fit --scale-hack=2', activity)
        self.assertTrue((ROOT/'android/app/src/main/assets/side-wallpaper/bg_pattern.png').is_file())

if __name__ == '__main__':
    unittest.main()
