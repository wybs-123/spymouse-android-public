"""Original iPad history reads and integration contracts; not device acceptance."""
from pathlib import Path
import sys, unittest
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'evidence/level-timer'))
from test_original_timer import machine, word, run_until, SCRATCH
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_LR, UC_ARM_REG_R10, UC_ARM_REG_SP

class Preview(unittest.TestCase):
    def test_original_button_sound_arguments(self):
        from unicorn.arm_const import UC_ARM_REG_R5, UC_ARM_REG_R2
        for sound in (-2, -1, 7):
            u=machine(); item=SCRATCH+0x1000; slot=SCRATCH+0x2000; manager=SCRATCH+0x3000
            word(u,item+0x94,sound); word(u,0x5669b4,slot); word(u,slot,manager); word(u,0x5f1600,42)
            u.reg_write(UC_ARM_REG_R5,item)
            run_until(u,0x1d74b2,[0x136908,0x1d74f2])
            if sound != -2:
                self.assertEqual(u.reg_read(UC_ARM_REG_R0),manager)
                self.assertEqual(u.reg_read(UC_ARM_REG_R1),42 if sound == -1 else sound)
                self.assertEqual(u.reg_read(UC_ARM_REG_R2),0)
    def test_original_map_boss_atlas_branch(self):
        for kind in (0,1,2,3):
            u=machine(); record=SCRATCH+0x1000; output=SCRATCH+0x2000
            word(u,record+0x3c,kind)
            word(u,u.reg_read(UC_ARM_REG_SP)+0x70,output)
            u.reg_write(UC_ARM_REG_R10,record)
            before=bytes(u.mem_read(record,0x168))
            destination=run_until(u,0x15ea8c,[0x15eaa2,0x15eaec])
            self.assertEqual(destination,0x15eaec if kind==1 else 0x15eaa2)
            if kind==1:
                self.assertEqual(int.from_bytes(u.mem_read(output,4),'little'),4)
                self.assertEqual(u.reg_read(UC_ARM_REG_R0),5)
            self.assertEqual(bytes(u.mem_read(record,0x168)),before)
    def test_preview_layout_contract(self):
        source=(ROOT/'src/spymouse_preview.rs').read_text(encoding='utf-8')
        self.assertIn('word(env, record + 0x3c)',source)
        self.assertIn('record_kind == 1',source)
        java=(ROOT/'android/app/src/main/java/org/touchhle/android/GoalPreview.java').read_text(encoding='utf-8')
        self.assertIn('bodyPaint.setTextSize(21)',java)
        self.assertIn('!boss && i<3',java)
        self.assertIn('int nodeScale = mapNodes.getWidth() / 592;',java)
        self.assertIn('new Rect(296*nodeScale,0,370*nodeScale,46*nodeScale)',java)
        self.assertIn('new RectF(145,213,367,351)',java)
        # Cell 4 of the eight-cell atlas must be selected at both resolutions.
        from PIL import Image
        for path, scale in [
            ('android/app/src/main/assets/goal-preview/map_nodes.png', 1),
            ('.tools/clarity-assets/world-batch-hd/ui/map_nodes.png', 2),
        ]:
            with self.subTest(path=path), Image.open(ROOT/path) as atlas:
                self.assertEqual(atlas.size, (592*scale, 46*scale))
                cell = atlas.width // 8
                self.assertEqual((4*cell, 5*cell), (296*scale, 370*scale))
        self.assertIn('entranceAnimator.isRunning()',java)
        self.assertIn('stopEntrance();',java)
    def test_original_history_bytes_are_independent_and_read_only(self):
        for flags in [(0,0,0),(1,0,0),(0,1,0),(0,0,1),(1,1,1)]:
            u=machine(); record=SCRATCH+0x1000; stop=0x17150a
            for i,value in enumerate(flags): u.mem_write(record+0x134+24*i,bytes([value]))
            before=bytes(u.mem_read(record,0x168))
            u.reg_write(UC_ARM_REG_R1,record);u.reg_write(UC_ARM_REG_LR,stop|1)
            run_until(u,0x1714dc,[stop])
            self.assertEqual(u.reg_read(UC_ARM_REG_R0),sum(flags))
            self.assertEqual(bytes(u.mem_read(record,0x168)),before)
    def test_original_hook_prologues_are_relocatable(self):
        u=machine()
        for address in [0x15baf8,0x15c0c4]:
            self.assertEqual(bytes(u.mem_read(address,8)),bytes.fromhex('f0 b5 03 af 2d e9 00 0d'))
    def test_no_profile_writes_or_early_boot(self):
        source=(ROOT/'src/spymouse_preview.rs').read_text(encoding='utf-8')
        self.assertNotIn('requestLevelBoot',source)
        self.assertNotIn('env.mem.write',source)
        self.assertIn('byte(env, at + 20)',source)
        self.assertIn('pending.token',source)
        self.assertIn('level == pending.level',source)
        self.assertIn('node == pending.node',source)
    def test_lifecycle_and_original_assets(self):
        java=(ROOT/'android/app/src/main/java/org/touchhle/android/MainActivity.java').read_text(encoding='utf-8')
        self.assertIn('goalPreview.cancel()',java)
        self.assertIn('touchHLE_preview.reply.tmp',java)
        for name in ['popup_pause_2','btn_play','btn_play_over','btn_back','btn_back_over','map_nodes']:
            self.assertTrue((ROOT/f'android/app/src/main/assets/goal-preview/{name}.png').is_file())
if __name__=='__main__':unittest.main()
