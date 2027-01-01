"""Build the isolated IPA-derived test asset; never read an Android game APK.

Requires capstone/unicorn in .tools/unlock-validation for machine-code tests.
Only the executable changes; every other IPA entry is checked byte-for-byte.
"""
import hashlib
import copy
import json
from pathlib import Path
import struct
import sys
import zipfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / '.tools/unlock-validation'))
from unicorn import Uc, UC_ARCH_ARM, UC_MODE_THUMB, UC_HOOK_CODE
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_R2, UC_ARM_REG_R3, UC_ARM_REG_R7, UC_ARM_REG_SP, UC_ARM_REG_LR
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB

SOURCE = ROOT.parent / 'SPYmouseHD 1.1.1.ipa'
ENTRY = 'Payload/SpyMouseHD.app/SpyMouseHD'
EXPECTED = '7509da00e521c96b86f8f8ca901157bbf6a2e832d8390ba1ec066a36eca2c90d'
OUT = ROOT / '.tools/all-levels-assets/all-levels'

def branch_w(source, target):
    delta = target - source - 4
    assert delta % 2 == 0 and -(1 << 24) <= delta < (1 << 24)
    value = delta & 0x1ffffff
    s, i1, i2 = (value >> 24) & 1, (value >> 23) & 1, (value >> 22) & 1
    return struct.pack('<HH', 0xf000 | (s << 10) | ((value >> 12) & 0x3ff),
                       0x9000 | ((1 ^ i1 ^ s) << 13) | ((1 ^ i2 ^ s) << 11) | ((value >> 1) & 0x7ff))

def machine_tests(original, patched):
    # Run the actual Thumb function, including its original index validation.
    count, profile, records, stack, stop = 150, 0x2000000, 0x2010000, 0x2100000, 0x2200000
    cases = 0
    for index in [-1, 0, 1, 83, 149, 150]:
        for image, unlocked in [(original, False), (patched, True)]:
            uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
            uc.mem_map(0x1000, (len(image) + 4095) & ~4095)
            uc.mem_write(0x1000, bytes(image))
            uc.mem_map(profile, 0x20000)
            uc.mem_map(stack, 0x10000)
            uc.mem_map(stop, 0x1000)
            uc.mem_write(profile + 480, struct.pack('<II', count, records))
            before = bytearray([0x5a] * (count * 360))
            for n in range(count):
                before[n * 360 + 237] = 0
                before[n * 360 + 240] = 0
            uc.mem_write(records, bytes(before))
            uc.reg_write(UC_ARM_REG_R0, profile)
            uc.reg_write(UC_ARM_REG_R1, index & 0xffffffff)
            uc.reg_write(UC_ARM_REG_R7, 0xabcdef)
            uc.reg_write(UC_ARM_REG_SP, stack + 0x8000)
            uc.reg_write(UC_ARM_REG_LR, stop | 1)
            errors = []
            def hook(engine, address, size, data):
                if address == 0xf51c0:  # original invalid-index diagnostic
                    errors.append(address)
                    engine.emu_stop()
            uc.hook_add(UC_HOOK_CODE, hook)
            uc.emu_start(0x171ce1, stop, count=100)
            if index < 0 or index >= count:
                assert errors, 'Original index guard must remain effective'
            else:
                assert uc.reg_read(UC_ARM_REG_R0) == records + index * 360
                expected = before[:]
                if unlocked:
                    expected[index * 360 + 237] = 1
                    expected[index * 360 + 240] = 1
                assert bytes(uc.mem_read(records, len(before))) == bytes(expected)
                assert uc.reg_read(UC_ARM_REG_R7) == 0xabcdef
                assert uc.reg_read(UC_ARM_REG_SP) == stack + 0x8000
            cases += 1
    for image, unlocked in [(original, False), (patched, True)]:
        for index in [-1, 0, 149, 150]:
            uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
            uc.mem_map(0x1000, (len(image) + 4095) & ~4095)
            uc.mem_write(0x1000, bytes(image))
            uc.mem_map(profile, 0x20000)
            uc.mem_map(stack, 0x10000)
            uc.mem_map(stop, 0x1000)
            uc.mem_write(profile + 480, struct.pack('<II', count, records))
            uc.reg_write(UC_ARM_REG_R0, profile)
            uc.reg_write(UC_ARM_REG_R1, index & 0xffffffff)
            uc.reg_write(UC_ARM_REG_SP, stack + 0x8000)
            uc.reg_write(UC_ARM_REG_LR, stop | 1)
            errors = []
            def hook(engine, address, size, data):
                if address == 0xf51c0:
                    errors.append(address)
                    engine.emu_stop()
            uc.hook_add(UC_HOOK_CODE, hook)
            uc.emu_start(0x172031, stop, count=100)
            if index < 0 or index >= count:
                assert errors
            else:
                assert uc.reg_read(UC_ARM_REG_R0) == (0 if unlocked else 1)
            cases += 1
        # Execute the actual world medal-threshold tail with low/high medal totals.
        for achieved in [0, 150, 252]:
            uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
            uc.mem_map(0x1000, (len(image) + 4095) & ~4095)
            uc.mem_write(0x1000, bytes(image))
            uc.reg_write(UC_ARM_REG_R0, 0)
            uc.reg_write(UC_ARM_REG_R1, 150)
            from unicorn.arm_const import UC_ARM_REG_R8
            uc.reg_write(UC_ARM_REG_R8, achieved)
            uc.emu_start(0x171ec1, 0x171ec6, count=8)
            assert uc.reg_read(UC_ARM_REG_R0) == (0 if unlocked or achieved >= 150 else 1)
            cases += 1
    return cases

def main():
    with zipfile.ZipFile(SOURCE) as source:
        original = source.read(ENTRY)
        assert hashlib.sha256(original).hexdigest() == EXPECTED, 'Unsupported source executable'
        patched = bytearray(original)
        changes = []
        def patch(address, expected, replacement, reason):
            offset = address - 0x1000
            assert bytes(patched[offset:offset + len(expected)]) == expected, hex(address)
            assert len(expected) == len(replacement)
            patched[offset:offset + len(expected)] = replacement
            changes.append(dict(address=hex(address), before=expected.hex(), after=replacement.hex(), reason=reason))
        # Mapped __TEXT padding: after the load commands, before __text; no section overlaps.
        assert 28 + struct.unpack_from('<I', original, 20)[0] < 0x2000
        assert struct.unpack_from('<I', original, 0)[0] == 0xfeedface
        helper = bytes.fromhex('01 fb 02 00 01 22 80 f8 ed 20 80 f8 f0 20 80 bd')
        patch(0x3000, bytes(len(helper)), helper,
              'Compute the valid level pointer, set visible/unlocked only, restore original function frame')
        patch(0x171d0a, bytes.fromhex('01 fb 02 00'), branch_w(0x171d0a, 0x3000),
              'Route valid getLevelData accesses through test-only unlock helper; retain invalid-index checks')
        patch(0x172068, bytes.fromhex('01 20'), bytes.fromhex('00 20'),
              'Valid levels report unlocked; original invalid-index path still reports locked')
        patch(0x171ec4, bytes.fromhex('01 20'), bytes.fromhex('00 20'),
              'Remove world medal requirement; retain original statistics outputs and computation')
        patch(0x1621f4, bytes.fromhex('91 f8 97 22'), bytes.fromhex('01 22 00 bf'),
              'Secret-level play-button gate: take already-available path without Facebook or save mutation')
        patch(0x283d14, bytes.fromhex('f0 b5 03 af 04 46 54 f7'), bytes.fromhex('01 21 80 f8 74 10 70 47'),
              'GuiOriginInfo update: hide only the legacy login-status widget (GuiItem hidden byte +0x74)')
        patch(0xfe19e, bytes.fromhex('00 f0 ec 80'), bytes.fromhex('00 bf 00 bf'),
              'Show the existing level timer HUD only; reuse original font, backing, formatTime and achievement elapsed time, without changing global flags')
        cases = machine_tests(original, patched)
        OUT.mkdir(parents=True, exist_ok=True)
        ipa = OUT / 'iPad.ipa'
        with zipfile.ZipFile(ipa, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=6) as dest:
            for info in source.infolist():
                dest.writestr(copy.copy(info), bytes(patched) if info.filename == ENTRY else source.read(info.filename))
        with zipfile.ZipFile(ipa) as dest:
            assert source.namelist() == dest.namelist()
            for name in source.namelist():
                if name != ENTRY:
                    assert source.read(name) == dest.read(name), name
    digest = hashlib.sha256(ipa.read_bytes()).hexdigest()
    (OUT / 'source.sha256').write_text(digest + '\n', encoding='utf-8')
    report = dict(source=str(SOURCE), source_executable_sha256=EXPECTED,
                  test_ipa_sha256=digest, machine_test_cases=cases,
                  changes=changes, status='Local machine-code and resource checks passed; device navigation pending',
                  helper_disassembly=[f'{i.address:x}: {i.mnemonic} {i.op_str}' for i in Cs(CS_ARCH_ARM, CS_MODE_THUMB).disasm(helper, 0x3000)])
    evidence = ROOT / 'evidence/all-levels'
    evidence.mkdir(parents=True, exist_ok=True)
    (evidence / 'build-report.json').write_text(json.dumps(report, ensure_ascii=False, indent=2), encoding='utf-8')
    print(json.dumps(report, ensure_ascii=False, indent=2))

if __name__ == '__main__':
    main()
