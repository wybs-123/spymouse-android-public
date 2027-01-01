"""Original iPad entry/trampoline and integration contracts, not gameplay QA."""
import re
import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'evidence/level-timer'))
import test_original_timer as original
from unicorn.arm_const import *


class GoalsIntegration(unittest.TestCase):
    def source(self):
        path = ROOT / 'src/spymouse_goals.rs'
        self.assertTrue(path.exists(), 'passive original-goal HUD is not implemented')
        return path.read_text(encoding='utf-8')

    def test_installed_only_for_checked_ipad_image(self):
        source = self.source()
        for contract in ['com.ea.spymouse.ipad.inc', '0x1621f4', '0xfe19e',
                         'invalidate_cache_range', 'render_original']:
            self.assertIn(contract, source)
        self.assertIn('crate::spymouse_goals::install(&mut env)',
                      (ROOT / 'src/environment.rs').read_text(encoding='utf-8'))

    def test_render_hook_prefix_and_trampoline_preserve_original_stack(self):
        source = self.source()
        self.assertIn('0x0fd234', source)
        prefix = bytes.fromhex('f0b503af2de9000d')
        original_cpu = original.machine()
        self.assertEqual(bytes(original_cpu.mem_read(0xfd234, 8)), prefix)
        stack = 0x110d000
        trampoline = 0x110e000

        def run(tramp, entry):
            cpu = original.machine()
            for i, register in enumerate([UC_ARM_REG_R4, UC_ARM_REG_R5,
                    UC_ARM_REG_R6, UC_ARM_REG_R7, UC_ARM_REG_R8,
                    UC_ARM_REG_R10, UC_ARM_REG_R11, UC_ARM_REG_LR]):
                cpu.reg_write(register, 0x1200100 + i * 4)
            cpu.reg_write(UC_ARM_REG_SP, stack)
            if tramp:
                cpu.mem_write(trampoline, prefix + bytes.fromhex('dff800f0')
                              + struct.pack('<I', entry + 9))
            cpu.emu_start((trampoline if tramp else entry) | 1,
                          entry + 8, count=8)
            return (cpu.reg_read(UC_ARM_REG_PC), cpu.reg_read(UC_ARM_REG_SP),
                    cpu.reg_read(UC_ARM_REG_R7), bytes(cpu.mem_read(stack-64, 64)))
        for entry in [0xfd234, 0x1050e0, 0x18ee54]:
            self.assertEqual(run(False, entry), run(True, entry))

    def test_original_icon_lookup_has_only_two_states(self):
        self.source()
        cpu = original.machine()
        for kind in range(30):
            for state in (0, 1):
                cpu.reg_write(UC_ARM_REG_R0, kind)
                cpu.reg_write(UC_ARM_REG_R1, state)
                cpu.reg_write(UC_ARM_REG_LR, 0x110f001)
                cpu.emu_start(0x1febfd, 0x110f000, count=24)
                self.assertEqual(cpu.reg_read(UC_ARM_REG_R0),
                    original.read_word(cpu, 0x5f1c30 + kind*8 + state*4))

    def test_read_only_goal_state_contract(self):
        source = self.source()
        self.assertIn('getTopScene', source)
        self.assertIn('Duration::from_millis(100)', source)
        self.assertIn('0x137bc', source)
        self.assertIn('ManagerTexture::unload', source)
        self.assertNotIn('std::fs::write', source)
        self.assertNotIn('touchHLE_offline_panel.request', source)
        # Writes are exclusively our trampoline and owned scratch space.
        self.assertNotRegex(source, r'mem\.write\([^,]*(?:LEVEL_STATE|profile|record)')

    def test_panel_calls_original_pause_and_checks_mouse_entry(self):
        source = self.source()
        for contract in ['0x1050e0', 'mouse_original', '0x103e00',
                         '0x57bdc', 'TouchAction::Pause', 'geometry.panel()',
                         'hud/hud_elem_left.png', 'hud/hud_elem_mid.png']:
            self.assertIn(contract, source)
        cpu = original.machine()
        self.assertEqual(bytes(cpu.mem_read(0x1050e0, 8)),bytes.fromhex('f0b503af2de9000d'))

    def test_already_bound_texture_is_not_a_load_failure(self):
        cpu = original.machine()
        manager = 0x1102000
        original.word(cpu, manager + 12, 7)
        cpu.reg_write(UC_ARM_REG_R0, manager)
        cpu.reg_write(UC_ARM_REG_R1, 7)
        cpu.reg_write(UC_ARM_REG_R2, 0)
        cpu.reg_write(UC_ARM_REG_LR, 0x110f001)
        cpu.emu_start(0x18ec45, 0x110f000, count=30)
        self.assertEqual(cpu.reg_read(UC_ARM_REG_R0), 0)
        # False means no new binding, not an invalid image. Native GuiItem
        # always draws after apply; copied that contract rather than guessing.
        self.assertNotIn('if !applied', self.source())

    def test_cached_handle_checked_before_reuse_or_release(self):
        self.assertGreaterEqual(self.source().count('texture_matches(env,'), 2)

    def test_releases_owned_references_before_original_manager_shutdown(self):
        self.assertIn('shutdown_original', self.source())
        self.assertIn('0x18ee54', self.source())
        cpu = original.machine()
        self.assertEqual(bytes(cpu.mem_read(0x18ee54, 8)), bytes.fromhex('f0b503af2de9000d'))


if __name__ == '__main__':
    unittest.main(verbosity=2)
