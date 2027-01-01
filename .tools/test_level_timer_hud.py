"""Exercise the actual original/patched iPad timer-HUD gate in Thumb mode.

This is not a gameplay test. It proves the isolated branch and resource scope.
"""
import hashlib
import struct
import sys
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / '.tools/unlock-validation'))
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_SP, UC_ARM_REG_R0, UC_ARM_REG_R4

ENTRY = 'Payload/SpyMouseHD.app/SpyMouseHD'
SOURCE = ROOT.parent / 'SPYmouseHD 1.1.1.ipa'
CANDIDATE = ROOT / '.tools/all-levels-assets/all-levels/iPad.ipa'
GATE = 0xFE19E
DRAW = 0xFE1A2
SKIP = 0xFE37A


def read_image(path):
    with zipfile.ZipFile(path) as archive:
        return archive.read(ENTRY)


def execute_gate(image, flag):
    cpu = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
    cpu.mem_map(0x1000, (len(image) + 4095) & ~4095)
    cpu.mem_write(0x1000, image)
    memory = 0x2000000
    cpu.mem_map(memory, 0x4000)
    slot, app, stack = memory, memory + 0x100, memory + 0x2000
    cpu.mem_write(slot, struct.pack('<I', app))
    cpu.mem_write(app + 6, bytes([flag]))
    cpu.mem_write(stack + 0x10, struct.pack('<I', slot))
    cpu.reg_write(UC_ARM_REG_SP, stack)
    cpu.reg_write(UC_ARM_REG_R4, 0x12345678)
    before = bytes(cpu.mem_read(memory, 0x4000))
    destinations = []

    def reached(engine, address, size, data):
        if address in (DRAW, SKIP):
            destinations.append(address)
            engine.emu_stop()

    cpu.hook_add(UC_HOOK_CODE, reached)
    cpu.emu_start(0xFE197, 0xFE390, count=12)
    assert len(destinations) == 1, destinations
    assert bytes(cpu.mem_read(memory, 0x4000)) == before, 'Gate modified app/save data'
    assert cpu.reg_read(UC_ARM_REG_SP) == stack
    assert cpu.reg_read(UC_ARM_REG_R4) == 0x12345678
    assert cpu.reg_read(UC_ARM_REG_R0) == flag
    return destinations[0]


class TimerHudTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.original = read_image(SOURCE)
        cls.candidate = read_image(CANDIDATE)

    def test_supported_original_and_existing_timer_branch(self):
        self.assertEqual(hashlib.sha256(self.original).hexdigest(),
                         '7509da00e521c96b86f8f8ca901157bbf6a2e832d8390ba1ec066a36eca2c90d')
        self.assertEqual(self.original[GATE - 0x1000:GATE - 0x1000 + 4],
                         bytes.fromhex('00f0ec80'))
        self.assertEqual(execute_gate(self.original, 0), SKIP)
        for flag in (1, 2, 255):
            self.assertEqual(execute_gate(self.original, flag), DRAW)

    def test_disabled_legacy_flag_now_renders_timer_without_mutating_it(self):
        self.assertEqual(execute_gate(self.candidate, 0), DRAW,
                         'The original timer HUD is still hidden by the legacy flag')

    def test_existing_enabled_timer_path_stays_enabled(self):
        for flag in range(1, 256):
            with self.subTest(flag=flag):
                self.assertEqual(execute_gate(self.candidate, flag), DRAW)

    def test_only_timer_branch_differs_from_preceding_candidate(self):
        with zipfile.ZipFile(ROOT / 'artifacts/spy-mouse-3.0.19-test.apk') as apk:
            import io
            with zipfile.ZipFile(io.BytesIO(apk.read('assets/all-levels/iPad.ipa'))) as ipa:
                previous = ipa.read(ENTRY)
        self.assertEqual(len(previous), len(self.candidate))
        expected = bytearray(previous)
        expected[GATE - 0x1000:GATE - 0x1000 + 4] = bytes.fromhex('00bf00bf')
        self.assertEqual(self.candidate, bytes(expected),
                         'Expected only the isolated timer-HUD conditional branch to change')

    def test_all_non_executable_ipa_entries_remain_original(self):
        with zipfile.ZipFile(SOURCE) as source, zipfile.ZipFile(CANDIDATE) as candidate:
            self.assertEqual(source.namelist(), candidate.namelist())
            for name in source.namelist():
                if name != ENTRY:
                    self.assertEqual(source.read(name), candidate.read(name), name)


if __name__ == '__main__':
    unittest.main()
