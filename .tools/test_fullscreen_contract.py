from pathlib import Path
import unittest
import xml.etree.ElementTree as ET
ROOT = Path(__file__).resolve().parents[1]
class Contracts(unittest.TestCase):
    def test_game_category(self):
        app = ET.parse(ROOT/'android/app/src/main/AndroidManifest.xml').getroot().find('application')
        self.assertEqual(app.get('{http://schemas.android.com/apk/res/android}appCategory'), 'game')
    def test_focus_restores_without_rotation_or_brightness_changes(self):
        code = (ROOT/'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        section = code.split('private void restoreGameFullscreen()')[1].split('private void installBundledGameResources()')[0]
        self.assertIn('setDecorFitsSystemWindows(false)', section)
        self.assertIn('if (hasFocus)', section)
        self.assertIn('controller.hide(android.view.WindowInsets.Type.systemBars())', section)
        self.assertIn('scheduleResumeFullscreen()', section)
        self.assertNotIn('setRequestedOrientation', section)
        self.assertNotIn('screenBrightness', section)
        self.assertNotIn('new SideWallpaper', code)
if __name__ == '__main__': unittest.main()
