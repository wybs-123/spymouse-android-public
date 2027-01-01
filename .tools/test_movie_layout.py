"""Static regression guard for Android VideoView's aspect-fit placement."""
from pathlib import Path
import unittest

class MovieLayoutTest(unittest.TestCase):
    def test_video_has_explicit_center_gravity(self):
        source = (Path(__file__).resolve().parents[1] / 'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        method = source.split('private void playMovieFile(', 1)[1].split('private void finishMovie(', 1)[0]
        self.assertIn('FrameLayout.LayoutParams', method,
                      'VideoView aspect-fit dimensions need parent-specific gravity; generic LayoutParams default to top-left')
        self.assertIn('Gravity.CENTER', method)

if __name__ == '__main__':
    unittest.main()
