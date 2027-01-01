"""Read-only original iPad timer evidence and machine-code tests.

Runs bounded original Thumb instruction ranges, not a full game or whole levels.
No APK input and no source IPA changes. Invoke with the project Python 3.11.
"""
from pathlib import Path
import hashlib
import struct
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / '.tools/unlock-validation'))
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import (
    UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3,
    UC_ARM_REG_R4, UC_ARM_REG_R5, UC_ARM_REG_R6, UC_ARM_REG_SP,
)

SOURCE = ROOT.parent / 'SPYmouseHD 1.1.1.ipa'
ENTRY = 'Payload/SpyMouseHD.app/SpyMouseHD'
EXPECTED = '7509da00e521c96b86f8f8ca901157bbf6a2e832d8390ba1ec066a36eca2c90d'
STATE = 0x5FA290
TIMER = STATE + 0x34
STACK = 0x1008000
SCRATCH = 0x1100000


with zipfile.ZipFile(SOURCE) as archive:
    IMAGE = archive.read(ENTRY)
assert hashlib.sha256(IMAGE).hexdigest() == EXPECTED
assert struct.unpack_from('<I', IMAGE)[0] == 0xFEEDFACE
SEGMENTS = []
cursor = 28
for _ in range(struct.unpack_from('<I', IMAGE, 16)[0]):
    command, size = struct.unpack_from('<II', IMAGE, cursor)
    if command == 1:
        name = IMAGE[cursor + 8:cursor + 24].split(b'\0', 1)[0].decode()
        vmaddr, vmsize, fileoff, filesize = struct.unpack_from('<IIII', IMAGE, cursor + 24)
        SEGMENTS.append((name, vmaddr, vmsize, fileoff, filesize))
    cursor += size


def machine():
    uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
    # A contiguous private emulated address space, with bytes placed according
    # to this exact Mach-O's segment commands (not a universal +0x1000 guess).
    uc.mem_map(0x1000, 0xA00000)
    for name, vmaddr, vmsize, fileoff, filesize in SEGMENTS:
        if name != '__PAGEZERO' and filesize:
            uc.mem_write(vmaddr, IMAGE[fileoff:fileoff + filesize])
    uc.mem_map(0x1000000, 0x200000)
    uc.reg_write(UC_ARM_REG_SP, STACK)
    return uc


def word(uc, address, value):
    uc.mem_write(address, struct.pack('<I', value & 0xffffffff))


def read_word(uc, address):
    return struct.unpack('<I', uc.mem_read(address, 4))[0]


def run_until(uc, start, stops):
    visited = []
    def stop(engine, address, size, user):
        if address in stops:
            visited.append(address)
            engine.emu_stop()
    handle = uc.hook_add(UC_HOOK_CODE, stop)
    try:
        uc.emu_start(start | 1, 0, count=150)
    finally:
        uc.hook_del(handle)
    assert len(visited) == 1, (hex(start), visited)
    return visited[0]


def test_elapsed_update():
    cases = 0
    for active in (0, 1):
        for initial in (0, 999, 59999, 60000, 3599999):
            for dt in (0, 1, 16, 33, 1000):
                uc = machine()
                word(uc, STACK, active)
                word(uc, STACK + 4, dt)
                word(uc, TIMER, initial)
                word(uc, STATE + 0x38, 2345)
                destination = run_until(uc, 0x102CDE, {0x102D1A, 0x102E58})
                assert destination == (0x102D1A if active else 0x102E58)
                assert read_word(uc, TIMER) == initial + (dt if active else 0)
                assert read_word(uc, STATE + 0x38) == 2345 + (dt if active else 0)
                cases += 1
    return cases


def test_goal_timer_branch():
    # Other goal prerequisites are assumed true. This exercises the original
    # time-specific arm (goal type 8), including the integer-second boundary.
    cases = 0
    for threshold in (0, 1, 10, 60, 3600):
        for elapsed in sorted({0, max(0, threshold*1000-1), threshold*1000,
                               threshold*1000+999, threshold*1000+1000}):
            for prerequisite in (0, 1):
                uc = machine()
                word(uc, STACK + 0x4C, STATE)
                word(uc, TIMER, elapsed)
                word(uc, SCRATCH, threshold)
                uc.reg_write(UC_ARM_REG_R4, prerequisite)
                uc.reg_write(UC_ARM_REG_R6, SCRATCH)
                destination = run_until(uc, 0x1729CE, {0x172F18, 0x172F1A})
                expected = bool(prerequisite) and elapsed // 1000 <= threshold
                assert (destination == 0x172F1A) == expected, (threshold, elapsed)
                assert read_word(uc, TIMER) == elapsed
                cases += 1
    return cases


def test_results_same_source():
    cases = 0
    for elapsed in (0, 1, 999, 1000, 59999, 60000, 60999, 61000, 3599999, 3600000):
        uc = machine()
        # __nl_symbol_ptr contains the internal relocation used by this path.
        assert read_word(uc, 0x566A34) == STATE
        word(uc, TIMER, elapsed)
        run_until(uc, 0x1ED35E, {0x1ED3CE})
        assert uc.reg_read(UC_ARM_REG_R2) == elapsed // 60000
        assert uc.reg_read(UC_ARM_REG_R3) == elapsed // 1000 % 60
        assert read_word(uc, TIMER) == elapsed
        cases += 1
    return cases


def test_original_hud_formatter():
    cases = 0
    for elapsed in (0, 9, 10, 99, 999, 1000, 59999, 60000, 61001, 3599999, 3600000):
        uc = machine()
        uc.reg_write(UC_ARM_REG_R0, SCRATCH)
        uc.reg_write(UC_ARM_REG_R1, elapsed)
        run_until(uc, 0x21CDF8, {0x21CE96})
        assert uc.reg_read(UC_ARM_REG_R2) == elapsed // 60000
        assert uc.reg_read(UC_ARM_REG_R3) == elapsed // 1000 % 60
        assert read_word(uc, uc.reg_read(UC_ARM_REG_SP)) == elapsed // 10 % 100
        cases += 1
    return cases


def test_original_hud_same_source():
    for elapsed in (0, 16, 999, 60000, 61001):
        uc = machine()
        word(uc, TIMER, elapsed)
        run_until(uc, 0xFE2DA, {0xFE2F6})
        assert uc.reg_read(UC_ARM_REG_R1) == elapsed
        assert uc.reg_read(UC_ARM_REG_R6) == STATE
        assert read_word(uc, TIMER) == elapsed
    return 5


def test_restart_zero_store():
    uc = machine()
    word(uc, TIMER, 123456)
    uc.reg_write(UC_ARM_REG_R5, 0)
    uc.reg_write(UC_ARM_REG_R6, STATE)
    run_until(uc, 0x1061A2, {0x1061A4})
    assert read_word(uc, TIMER) == 0
    return 1


if __name__ == '__main__':
    print('Source executable SHA-256:', EXPECTED)
    print('Mach-O segments:', SEGMENTS)
    total = 0
    for test in (test_elapsed_update, test_goal_timer_branch, test_results_same_source,
                 test_original_hud_formatter, test_original_hud_same_source,
                 test_restart_zero_store):
        count = test()
        total += count
        print(f'{test.__name__}: {count} original-instruction cases PASS')
    print(f'TOTAL: {total} bounded original-instruction cases PASS (not device gameplay)')
