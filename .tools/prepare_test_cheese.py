"""Test-only currency facade; preserves the real wallet and all other IPA entries."""
import copy
import hashlib
import json
import struct
import zipfile
from build_all_levels_ipa import ROOT, SOURCE, ENTRY, EXPECTED, Uc, UC_ARCH_ARM, UC_MODE_THUMB
from unicorn.arm_const import UC_ARM_REG_R0, UC_ARM_REG_R1, UC_ARM_REG_SP, UC_ARM_REG_LR

path = ROOT / '.tools/all-levels-assets/all-levels/iPad.ipa'
with zipfile.ZipFile(SOURCE) as z:
    original = z.read(ENTRY)
assert hashlib.sha256(original).hexdigest() == EXPECTED
patches = [(0x221168, bytes.fromhex('f0b503af4df8048d'), bytes.fromhex('004870479f860100')),
           (0x2211c4, bytes.fromhex('f0b503af'), bytes.fromhex('01207047'))]
with zipfile.ZipFile(path) as z:
    entries = [(copy.copy(info), z.read(info.filename)) for info in z.infolist()]
image = bytearray(dict((i.filename,d) for i,d in entries)[ENTRY])
for address, before, after in patches:
    offset = address - 0x1000
    assert original[offset:offset+len(before)] == before
    assert image[offset:offset+len(before)] in (before, after)
    image[offset:offset+len(after)] = after
# Execute the real patched Thumb entry points and verify no wallet mutation.
for address, result in [(0x221168, 99999), (0x2211c4, 1)]:
    for amount in [0, 1, 99999, 100000]:
        uc = Uc(UC_ARCH_ARM, UC_MODE_THUMB)
        uc.mem_map(0x1000, (len(image)+4095)&~4095)
        uc.mem_write(0x1000, bytes(image))
        uc.mem_map(0x2000000, 0x20000)
        wallet = bytes(range(64))
        uc.mem_write(0x2000000, wallet)
        uc.reg_write(UC_ARM_REG_R0, 0x2000000)
        uc.reg_write(UC_ARM_REG_R1, amount)
        uc.reg_write(UC_ARM_REG_SP, 0x2010000)
        uc.reg_write(UC_ARM_REG_LR, 0x2011001)
        uc.emu_start(address | 1, 0x2011000, count=10)
        assert uc.reg_read(UC_ARM_REG_R0) == result
        assert bytes(uc.mem_read(0x2000000,64)) == wallet
        assert uc.reg_read(UC_ARM_REG_SP) == 0x2010000
temp = path.with_suffix('.cheese.tmp')
with zipfile.ZipFile(temp,'w') as z:
    for info,data in entries:
        z.writestr(info,bytes(image) if info.filename == ENTRY else data)
with zipfile.ZipFile(temp) as z:
    for info,data in entries:
        assert z.read(info.filename) == (bytes(image) if info.filename==ENTRY else data)
temp.replace(path)
digest = hashlib.sha256(path.read_bytes()).hexdigest()
path.with_name('source.sha256').write_text(digest+'\n',encoding='utf-8')
print(json.dumps({'ipa_sha256':digest,'machine_cases':8,'wallet_unchanged':True}))
