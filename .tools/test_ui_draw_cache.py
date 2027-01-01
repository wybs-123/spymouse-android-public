"""Source contracts for allocation-free preview text drawing; not device tests."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / 'android/app/src/main/java/org/touchhle/android'

class DrawCache(unittest.TestCase):
    def test_preview_does_not_relayout_during_animation(self):
        code = (JAVA / 'GoalPreview.java').read_text(encoding='utf-8')
        draw = code.split('@Override protected void onDraw', 1)[1].split('@Override public boolean onTouchEvent', 1)[0]
        for expensive in ['StaticLayout.Builder', '.split(', 'Integer.parseInt', 'new TextPaint']:
            self.assertNotIn(expensive, draw)
        self.assertIn('prepareRequirements();', code.split('void show(', 1)[1].split('private void stopEntrance', 1)[0])
        self.assertIn('new TextPaint(text)', code)
        self.assertIn('requirementLayouts[i] = null;', code)
    def test_sidebar_heartbeat_does_not_reorder_visible_view(self):
        code = (JAVA / 'GoalSidebar.java').read_text(encoding='utf-8')
        self.assertIn('if (value.equals(payload) && getVisibility() == VISIBLE) return;', code)
        self.assertIn('if (getVisibility() != VISIBLE)', code)

if __name__ == '__main__': unittest.main()
