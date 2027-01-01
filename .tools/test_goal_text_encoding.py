"""Check the original iPad ManagerStrings character store, not just symbols."""
import sys, struct, unittest
from pathlib import Path
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root/'evidence/level-timer'))
import test_original_timer as original
from unicorn.arm_const import *

class GoalText(unittest.TestCase):
    def test_original_store_is_four_byte_unicode(self):
        cpu = original.machine()
        base = 0x1101000
        expected = '在30秒内完成。'
        for index, character in enumerate(expected + '\0'):
            cpu.reg_write(UC_ARM_REG_R0, base)
            cpu.reg_write(UC_ARM_REG_R10, index)
            cpu.reg_write(UC_ARM_REG_R11, ord(character))
            cpu.emu_start(0x16cef9, 0x16cefc, count=1)
        raw = bytes(cpu.mem_read(base, (len(expected)+1)*4))
        self.assertEqual(raw.decode('utf-32-le').rstrip('\0'), expected)
        # Regression: interpreting this buffer as a C UTF-8 string truncates
        # or errors before producing the original requirement.
        self.assertNotEqual(raw.split(b'\0')[0].decode('utf-8', errors='replace'), expected)
        source = (root/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        self.assertIn('step_by(4)', source)
        self.assertIn('char::from_u32(codepoint)', source)

if __name__ == '__main__': unittest.main()
