"""Bounded original-instruction and integration checks, not device acceptance."""
import sys, unittest, struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'evidence/level-timer'))
from test_original_timer import machine, word, read_word, run_until, SCRATCH
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_LR

class Revision(unittest.TestCase):
    def test_original_title_lookup(self):
        u=machine(); manager=SCRATCH+0x1000; record=SCRATCH+0x2000
        word(u,0x5fbed8,manager); word(u,record+0x14,938)
        u.reg_write(UC_ARM_REG_R0,record)
        run_until(u,0x222790,{0x2227a6})
        self.assertEqual(u.reg_read(UC_ARM_REG_R0),manager)
        self.assertEqual(u.reg_read(UC_ARM_REG_R1),938)
        word(u,manager+4+938*4,SCRATCH+0x4000)
        u.reg_write(UC_ARM_REG_LR,0x1001001)
        run_until(u,0x16ccf0,{0x1001000})
        self.assertEqual(u.reg_read(UC_ARM_REG_R0),SCRATCH+0x4000)

    def test_timer_hook_relocatable_prefix(self):
        u=machine()
        self.assertEqual(bytes(u.mem_read(0x21cdf8,8)),bytes.fromhex('b0 b5 02 af 81 b0 04 46'))
        # The existing caller still reads the original achievement timer.
        for elapsed in (0,999,1000,59999,60000,61001):
            word(u,0x5fa290+0x34,elapsed)
            run_until(u,0xfe2da,{0xfe2f6})
            self.assertEqual(u.reg_read(UC_ARM_REG_R1),elapsed)

    def test_history_has_display_priority_without_save_write(self):
        rust=(ROOT/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        helper=rust.split('fn historical_goals',1)[1].split('fn format_hud_time',1)[0]
        self.assertIn('data[0x134 + 24 * i]',helper)
        self.assertNotIn('env.mem.write',helper)
        self.assertIn('if historical[index] && goals[index].is_some() { "H" }',rust)
        java=(ROOT/'android/app/src/main/java/org/touchhle/android/GoalSidebar.java').read_text(encoding='utf-8')
        self.assertIn('0xffff6938',java)
        self.assertIn('已完成 · ',java)
        self.assertIn('return false;',java)

    def test_preview_title_size_and_animation(self):
        rust=(ROOT/'src/spymouse_preview.rs').read_text(encoding='utf-8')
        self.assertIn('fields.push(level_title(env, record))',rust)
        java=(ROOT/'android/app/src/main/java/org/touchhle/android/GoalPreview.java').read_text(encoding='utf-8')
        self.assertIn('fields[8]',java)
        self.assertIn('scale=0.8f*',java)
        self.assertIn('OvershootInterpolator',java)
        self.assertIn('entranceAnimator.isRunning()',java)

    def test_timer_change_is_hud_only(self):
        rust=(ROOT/'src/spymouse_goals.rs').read_text(encoding='utf-8')
        self.assertIn('== 0xfe2fb',rust)
        self.assertIn('original.call_from_host(env, (this, elapsed))',rust)
        self.assertIn('if hud && elapsed >= 0',rust)

if __name__=='__main__':unittest.main()
