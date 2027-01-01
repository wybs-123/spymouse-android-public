"""Execute supplied guest instructions, not a reimplementation of their rules."""
import sys,struct,zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'.tools/unlock-validation'))
from unicorn import Uc,UC_ARCH_ARM,UC_MODE_THUMB
from unicorn.arm_const import *
from fontTools.ttLib import TTFont
with zipfile.ZipFile(ROOT/'.tools/all-levels-assets/all-levels/iPad.ipa') as z:
    data=z.read('Payload/SpyMouseHD.app/SpyMouseHD')
u=Uc(UC_ARCH_ARM,UC_MODE_THUMB)
u.mem_map(0x1000,(len(data)+4095)&~4095);u.mem_write(0x1000,data)
base=0x2000000;stop=0x2100000
u.mem_map(base,0x100000);u.mem_map(stop,4096)
cases=0
for flag in [0,1]:
    u.mem_write(base,bytes(1024));u.mem_write(base+0x297,bytes([flag]))
    u.reg_write(UC_ARM_REG_R1,base);u.reg_write(UC_ARM_REG_R2,0)
    u.emu_start(0x1621f5,0x1621f8,count=2)
    assert u.reg_read(UC_ARM_REG_R2)==1
    assert u.mem_read(base+0x297,1)==bytes([flag]),'Do not write social flags to save'
    cases+=1
u.mem_write(base,bytes(256));u.reg_write(UC_ARM_REG_R0,base);u.reg_write(UC_ARM_REG_LR,stop|1)
u.emu_start(0x283d15,stop,count=10)
expected=bytearray(256);expected[0x74]=1
assert u.mem_read(base,256)==expected;cases+=1
for weight in ['Regular','Bold']:
    f=TTFont(ROOT/f'touchHLE_fonts/NotoSansCJKsc-{weight}.otf')
    raw=f.reader['cmap']
    records=[struct.unpack_from('>HHI',raw,4+i*8) for i in range(struct.unpack_from('>H',raw,2)[0])]
    off=next(o for p,e,o in records if p==3 and e==1)
    n=struct.unpack_from('>H',raw,off+6)[0]//2
    arrays=[struct.unpack_from('>'+str(n)+'H',raw,off+14),
            struct.unpack_from('>'+str(n)+'H',raw,off+16+2*n),
            struct.unpack_from('>'+str(n)+'H',raw,off+16+4*n),
            struct.unpack_from('>'+str(n)+'H',raw,off+16+6*n)]
    ptrs=[base+0x1000+i*0x10000 for i in range(4)]
    u.mem_write(base,struct.pack('<6I',0,n,*ptrs))
    for ptr,array in zip(ptrs,arrays):u.mem_write(ptr,struct.pack('<'+'H'*n,*array))
    for cp,glyph in f.getBestCmap().items():
        if cp>65534:continue
        u.reg_write(UC_ARM_REG_R0,base);u.reg_write(UC_ARM_REG_R1,cp);u.reg_write(UC_ARM_REG_LR,stop|1)
        u.emu_start(0x283599,stop,count=50000)
        assert u.reg_read(UC_ARM_REG_R0)==f.getGlyphID(glyph),(weight,hex(cp))
        cases+=1
print(f'PASS: {cases} original ARM guest execution cases (secret gate, widget isolation, full BMP font mappings)')
