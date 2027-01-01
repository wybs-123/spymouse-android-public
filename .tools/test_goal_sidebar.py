"""Source integration contracts; device tests must verify real touch pass-through."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
class Sidebar(unittest.TestCase):
    def test_goal_text_ids_are_resolved_on_private_records(self):
        code = (ROOT/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        self.assertIn('env.mem.alloc(72)', code)
        self.assertIn('guest(0x1fee1c).call_from_host(env, (scratch,))', code)
        self.assertIn('scratch.to_bits() + index as u32 * 24', code)
        self.assertIn('env.mem.free(scratch.cast())', code)
    def test_style_is_anchored_below_top_left_hud(self):
        code = (ROOT/'android/app/src/main/java/org/touchhle/android/GoalSidebar.java').read_text(encoding='utf-8')
        self.assertIn('gameLeft + 20 * scale', code)
        self.assertIn('gameTop + 66 * scale', code)
        self.assertIn('goal-ui/SPYmouse_efigs.ttf', code)
    def test_guest_only_observes_and_never_hooks_input(self):
        code = (ROOT/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        self.assertNotIn('spy_goals_panel_touch', code)
        self.assertNotIn('panel_texture(', code)
        self.assertIn('0x1fec18', code)
        self.assertIn('touchHLE_goals.request', code)
    def test_android_overlay_is_touch_transparent(self):
        path = ROOT/'android/app/src/main/java/org/touchhle/android/GoalSidebar.java'
        self.assertTrue(path.exists(), 'text sidebar has not been implemented')
        code = path.read_text(encoding='utf-8')
        self.assertIn('dispatchTouchEvent', code)
        self.assertIn('return false;', code)
        self.assertIn('setFocusable(false)', code)
        self.assertIn('drawText', code)
    def test_activity_polls_and_expires_stale_overlay(self):
        code = (ROOT/'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        self.assertIn('processGoalSidebar();', code)
        self.assertIn('touchHLE_goals.request', code)
        self.assertIn('goalSidebar.hideStale', code)
if __name__ == '__main__': unittest.main()
