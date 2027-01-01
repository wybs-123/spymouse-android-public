"""Integration guards, separate from the executable decoder tests."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]

class Contract(unittest.TestCase):
    def test_utf32_is_integrated(self):
        source = (ROOT/'src/frameworks/foundation/ns_string.rs').read_text(encoding='utf-8')
        self.assertIn('utf32::decode', source)
        self.assertEqual(source.count('let Some(host_object) = StringHostObject::decode'), 4)
    def test_rating_is_guarded(self):
        source = (ROOT/'src/spymouse_offline.rs').read_text()
        self.assertIn('0x16310c', source)
        self.assertIn('spy_offline_rate_app', source)
        self.assertIn('0xb0,0xb5,0x02,0xaf,0x05,0x46,0x00,0x20', source)

if __name__ == '__main__': unittest.main()
