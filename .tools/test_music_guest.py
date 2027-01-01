"""Bounded ORIGINAL iPad Thumb EOF branches, not an audio/device simulation."""
from pathlib import Path
import sys
import unittest
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'evidence/level-timer'))
from test_original_timer import machine, word, read_word, run_until, STACK, SCRATCH
from unicorn.arm_const import UC_ARM_REG_R0

class MusicEOF(unittest.TestCase):
    def setup_guest(self, status, packets):
        u = machine()
        u.reg_write(UC_ARM_REG_R0, status & 0xffffffff)
        manager, vector, track, buffer, cursor = [SCRATCH + x for x in (0, 0x100, 0x200, 0x500, 0x600)]
        for offset, value in [(0x7c, manager), (0x80, buffer), (0x84, packets * 4),
                              (0x88, packets), (0x78, cursor), (0x44, manager + 0x2c)]:
            word(u, STACK + offset, value)
        word(u, manager + 0x28, vector)
        word(u, manager + 0x2c, vector + 4)
        word(u, manager + 0x34, 0)
        word(u, vector, track)
        word(u, cursor, 12345)
        return u, cursor

    def test_old_eof_exits_before_rewind(self):
        u, cursor = self.setup_guest(-39, 0)
        self.assertEqual(run_until(u, 0x153c2a, [0x1539d8, 0x153a72]), 0x1539d8)
        self.assertEqual(read_word(u, cursor), 12345)

    def test_normalized_zero_packets_rewinds_current_track(self):
        u, cursor = self.setup_guest(0, 0)
        self.assertEqual(run_until(u, 0x153c2a, [0x1539d8, 0x153a72]), 0x153a72)
        self.assertEqual(read_word(u, cursor), 0)
        self.assertEqual(read_word(u, cursor + 4), 0)

    def test_final_partial_buffer_is_not_discarded(self):
        u, _ = self.setup_guest(0, 7)
        self.assertEqual(run_until(u, 0x153c2a, [0x1539d8, 0x153cba]), 0x153cba)

if __name__ == '__main__':
    unittest.main()
