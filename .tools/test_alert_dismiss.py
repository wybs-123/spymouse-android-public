"""Regression guard for the actual missing selector, not full UIKit behavior."""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
class Alert(unittest.TestCase):
    def test_programmatic_dismiss_is_implemented(self):
        code=(ROOT/'src/frameworks/uikit/ui_view/ui_alert_view.rs').read_text(encoding='utf-8')
        self.assertIn('dismissWithClickedButtonIndex:(NSInteger)index',code)
        self.assertIn('willDismissWithButtonIndex:index',code)
        self.assertIn('didDismissWithButtonIndex:index',code)
        self.assertNotIn('clickedButtonAtIndex:index',code)
if __name__=='__main__': unittest.main()
