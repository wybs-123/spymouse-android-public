from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
class HudCoupling(unittest.TestCase):
    def test_original_hud_gate_precedes_sampling_throttle(self):
        code = (ROOT/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        observer = code[code.index('fn observe('):]
        self.assertIn('left_hud_visible(env, this)', observer)
        self.assertLess(observer.index('left_hud_visible(env, this)'), observer.index('Duration::from_millis(100)'))
        for field in ['0xb8', '0x100', '0x118', '0x137bc']:
            self.assertIn(field, code)
if __name__ == '__main__': unittest.main()
