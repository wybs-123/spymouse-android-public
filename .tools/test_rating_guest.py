"""Validate original rating entry and the actual crashing UTF-32 call setup."""
from pathlib import Path
import sys, unittest
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/'evidence/level-timer'))
from test_original_timer import machine, SCRATCH, read_word
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3, UC_ARM_REG_R4, UC_ARM_REG_R5, UC_ARM_REG_R6, UC_ARM_REG_R11, UC_ARM_REG_SP, UC_ARM_REG_LR

class Rating(unittest.TestCase):
    def test_rating_prefix_and_flag(self):
        u = machine()
        self.assertEqual(bytes(u.mem_read(0x16310c, 8)), bytes.fromhex('b0b502af05460020'))
        # Original ShowRateApp writes its bool to scene + 0x15a0c.
        u.reg_write(UC_ARM_REG_R5, SCRATCH)
        u.reg_write(UC_ARM_REG_R4, 1)
        u.emu_start(0x16313d, 0x163146, count=3)
        self.assertEqual(bytes(u.mem_read(SCRATCH + 0x15a0c, 1)), b'\x01')

    def test_real_crash_argument_setup(self):
        u = machine()
        u.reg_write(UC_ARM_REG_R0, 18)
        u.reg_write(UC_ARM_REG_R5, SCRATCH + 0x100)
        u.reg_write(UC_ARM_REG_R6, SCRATCH + 0x200)
        u.reg_write(UC_ARM_REG_R11, SCRATCH + 0x300)
        u.emu_start(0x2743b1, 0x2743c2, count=8)
        self.assertEqual(read_word(u, u.reg_read(UC_ARM_REG_SP)), 0x9c000100)
        self.assertEqual(u.reg_read(UC_ARM_REG_R3), 72)
        self.assertEqual(u.reg_read(UC_ARM_REG_R2), SCRATCH + 0x300)

if __name__ == '__main__': unittest.main()
