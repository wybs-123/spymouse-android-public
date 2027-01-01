"""Read-only bounded original iPad goal-rule tests; external libraries stubbed.

Imports the existing original-IPA hash and Mach-O loader. Stubbed C++ string
operations use a trivial pointer representation ONLY in private test memory;
no claim is made that they test the original allocator/string implementation.
"""
import sys
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'evidence/level-timer'))
import test_original_timer as original
from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_READ
from unicorn.arm_const import *

PROFILE, RECORD, STATE, STRING, STOP = (0x1100000, 0x1101000, 0x1102000, 0x1103000, 0x110F000)
GOAL_NAMES = 0x5F5C20
METRIC_GLOBALS = 0x5FDB40


def text(uc, address):
    return uc.mem_read(address, 160).split(b'\0', 1)[0].decode('ascii')


def machine():
    uc = original.machine()
    uc.reg_write(UC_ARM_REG_C1_C0_2, 0xF00000)
    uc.reg_write(UC_ARM_REG_FPEXC, 0x40000000)
    uc.reg_write(UC_ARM_REG_LR, STOP | 1)
    return uc


def stub_string(uc, address):
    r0, r1 = uc.reg_read(UC_ARM_REG_R0), uc.reg_read(UC_ARM_REG_R1)
    if address == 0x47ECB0:  # string(const char*, allocator)
        original.word(uc, r0, r1)
    elif address == 0x47ECBC:  # string copy
        original.word(uc, r0, original.read_word(uc, r1))
    elif address not in (0x47EB24, 0x47EB30, 0x47ECE0, 0x47E9D4, 0x47E9EC,
                         0x47ED88, 0x47EE78):
        return False
    uc.reg_write(UC_ARM_REG_PC, uc.reg_read(UC_ARM_REG_LR))
    return True


def metric_name_map():
    uc = machine()
    result = {}
    def hook(engine, address, size, user):
        if address == 0x47ECB0:
            dst, src = engine.reg_read(UC_ARM_REG_R0), engine.reg_read(UC_ARM_REG_R1)
            if METRIC_GLOBALS <= dst <= METRIC_GLOBALS + 0xC4:
                result[dst] = text(engine, src)
                if dst == METRIC_GLOBALS + 0xC4:
                    engine.emu_stop()
        if 0x47E000 <= address < 0x480000:
            assert stub_string(engine, address), hex(address)
    uc.hook_add(UC_HOOK_CODE, hook)
    uc.emu_start(0x17F225, STOP, count=6000)
    assert result[METRIC_GLOBALS + 0x18] == 'path_started', result
    return result


METRICS = metric_name_map()


def goal_case(kind, threshold=0, metric_value=0, *, second=-1, second_threshold=0,
              elapsed=0, score=0, history=0, disqualified=0):
    uc = machine()
    original.word(uc, PROFILE + 0x1E0, 1)
    original.word(uc, PROFILE + 0x1E4, RECORD)
    original.word(uc, STATE + 4, 0)
    original.word(uc, STATE + 0x34, elapsed)
    original.word(uc, STATE + 0x48, score)
    uc.mem_write(STATE + 0x57, bytes([disqualified]))
    uc.mem_write(RECORD + 0x120, struct.pack('<iiiiIBBxx', kind, second, threshold, second_threshold, 0, history, 0))
    for address in METRICS:
        original.word(uc, address, address)
    original.word(uc, 0x56694C, 0x5FBF7C)
    original.word(uc, 0x5FBF7C, STRING)
    uc.reg_write(UC_ARM_REG_R0, PROFILE)
    uc.reg_write(UC_ARM_REG_R1, 0)
    uc.reg_write(UC_ARM_REG_R2, STATE)
    requested = []
    read_offsets = set()
    def memory(engine, access, address, size, value, user):
        if PROFILE <= address < PROFILE + 0x1000:
            read_offsets.add(address - PROFILE)
    def hook(engine, address, size, user):
        if address == 0x1E3D78:
            key = original.read_word(engine, engine.reg_read(UC_ARM_REG_R1))
            requested.append(METRICS.get(key, hex(key)))
            engine.reg_write(UC_ARM_REG_R0, metric_value)
            engine.reg_write(UC_ARM_REG_PC, engine.reg_read(UC_ARM_REG_LR))
        elif 0x47E000 <= address < 0x480000:
            assert stub_string(engine, address), hex(address)
        elif address == 0xF3418:  # all_crumbs requests game scene
            engine.reg_write(UC_ARM_REG_R0, 0)
            engine.reg_write(UC_ARM_REG_PC, engine.reg_read(UC_ARM_REG_LR))
    uc.hook_add(UC_HOOK_CODE, hook)
    uc.hook_add(UC_HOOK_MEM_READ, memory)
    uc.emu_start(0x172649, STOP, count=3000)
    assert uc.reg_read(UC_ARM_REG_PC) == STOP
    return uc.reg_read(UC_ARM_REG_R0), requested, read_offsets


def names_and_rules():
    uc = machine()
    rows = []
    for kind in range(30):
        name = text(uc, original.read_word(uc, GOAL_NAMES + 4*kind))
        target = 0x1727DE + 2*struct.unpack('<H', uc.mem_read(0x1727DE + 2*kind, 2))[0]
        passed, metric, offsets = goal_case(kind, threshold=2, metric_value=1, score=1)
        rows.append((kind, name, hex(target), metric, passed, sorted(offsets)))
    return rows


def test_rules():
    cases = 0
    upper = [9, 10, 11, *range(16, 30)]
    lower = [*range(1, 8), 12, 14]
    for kind in upper + lower:
        for threshold in (0, 1, 3):
            for count in (0, 1, 2, 3, 4):
                actual, _, offsets = goal_case(kind, threshold, count)
                expected = count <= threshold if kind in upper else count >= threshold
                assert bool(actual) == expected, (kind, threshold, count, actual)
                assert offsets == {0x1E0, 0x1E4}, offsets
                cases += 1
    for elapsed in (0, 999, 1000, 60999, 61000):
        actual, _, _ = goal_case(8, 60, elapsed=elapsed)
        assert bool(actual) == (elapsed // 1000 <= 60)
        cases += 1
    for count in (0, 1, 2, 10):
        for threshold in (0, 1, 10):
            actual, _, _ = goal_case(13, threshold, count)
            assert bool(actual) == (count == 0)
            cases += 1
    for score in (0, 1, 2, 3):
        actual, _, _ = goal_case(0, 2, score=score)
        assert bool(actual) == (score >= 2)
        cases += 1
    for first in (8, 9):
        for second in (0, 8, 11):
            for elapsed in (0, 2000):
                for score in (0, 2):
                    for count in (0, 2):
                        actual, _, _ = goal_case(first, 1, count, second=second,
                                                second_threshold=1, elapsed=elapsed, score=score)
                        a = elapsed//1000 <= 1 if first == 8 else count <= 1
                        b = {0: score >= 1, 8: elapsed//1000 <= 1, 11: count <= 1}[second]
                        assert bool(actual) == (a and b)
                        cases += 1
    # A historical star bypasses this run's condition; reason not to use the
    # real Profile record blindly for a "current-run satisfied" label.
    for history in (0, 1):
        actual, _, _ = goal_case(8, 0, elapsed=10000, history=history)
        assert bool(actual) == bool(history)
        cases += 1
    for kind in (-1, 0, 8, 30, 31):
        actual, _, _ = goal_case(kind, 10, history=1, disqualified=1)
        assert actual == 0
        cases += 1
    return cases


def test_completion_flags():
    """Bounded writers/consumers only, not whole level completion or skipping."""
    cases = 0
    # Original skip action explicitly sets BOTH success and the +0x57 guard.
    uc = machine()
    original.word(uc, 0x566A34, original.STATE)
    original.word(uc, 0x566920, STRING)
    original.run_until(uc, 0x1FA766, {0x1FA78E})
    assert uc.mem_read(original.STATE + 0x19, 1) == b'\x01'
    assert uc.mem_read(original.STATE + 0x57, 1) == b'\x01'
    cases += 1
    # Original initGame clears +0x18 and +0x19, using its known zero register.
    uc = machine()
    uc.mem_write(original.STATE + 0x18, b'\x01\x01')
    uc.reg_write(UC_ARM_REG_R5, 0)
    uc.reg_write(UC_ARM_REG_R6, original.STATE)
    original.run_until(uc, 0x106172, {0x10617A})
    assert uc.mem_read(original.STATE + 0x18, 2) == b'\x00\x00'
    cases += 1
    # The hideable successful-exit write resolves the original non-lazy pointer.
    uc = machine()
    original.word(uc, 0x566A34, original.STATE)
    uc.reg_write(UC_ARM_REG_R6, STRING)
    uc.reg_write(UC_ARM_REG_R10, 1)
    original.run_until(uc, 0x1B4E00, {0x1B4E1A})
    assert uc.mem_read(original.STATE + 0x18, 2) == b'\x01\x01'
    cases += 1
    for success in (0, 1):
        uc = machine()
        uc.mem_write(original.STATE + 0x19, bytes([success]))
        original.word(uc, STRING, PROFILE)
        uc.reg_write(UC_ARM_REG_R4, original.STATE)
        uc.reg_write(UC_ARM_REG_R5, STRING)
        uc.reg_write(UC_ARM_REG_R6, 7)
        called = original.run_until(uc, 0x10010C, {0x1735E8, 0x17109C})
        assert called == (0x1735E8 if success else 0x17109C)
        assert uc.reg_read(UC_ARM_REG_R0) == PROFILE
        assert uc.reg_read(UC_ARM_REG_R1) == 7
        if success:
            assert uc.reg_read(UC_ARM_REG_R2) == original.STATE
        cases += 1
    return cases


if __name__ == '__main__':
    print('Original Profile-unit metric constants:')
    for address, name in METRICS.items():
        print(hex(address), name)
    print('kind / original name / branch / metric / result at value1 threshold2 / Profile offsets')
    for row in names_and_rules():
        print(row)
    print('PASS:', test_rules(), 'original-rule cases with stubbed metric values; not gameplay')
    print('PASS:', test_completion_flags(), 'bounded completion/skip flag cases; not gameplay')
