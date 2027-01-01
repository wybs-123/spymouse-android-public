"""Annotate statically resolvable Objective-C selectors in the provided IPA binary."""
import sys, struct
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT/'.tools/unlock-validation'))
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB
data = (ROOT/'.tmp-ipad-native/Payload/SpyMouseHD.app/SpyMouseHD').read_bytes()
def word(va):
    if 0x1000 <= va <= len(data)+0x1000-4:
        return struct.unpack_from('<I', data, va-0x1000)[0]
def string(va):
    if va is None or not 0x1000 <= va < len(data)+0x1000:
        return None
    value=data[va-0x1000:va-0x1000+160].split(b'\0')[0]
    if value and all(32<=c<127 for c in value):
        return value.decode()
for start,end in [(0x1fd7e8,0x1fd850),(0x1fd930,0x1fd9a4),(0x1fe890,0x1fe9e8),(0x1fe9e8,0x1feb5c),(0x110a8c,0x110b70)]:
    regs={}
    print(hex(start))
    for ins in Cs(CS_ARCH_ARM,CS_MODE_THUMB).disasm(data[start-0x1000:end-0x1000],start):
        op=ins.mnemonic.replace('.w',''); args=ins.op_str.split(', ')
        try:
            if op=='movw': regs[args[0]]=int(args[1].lstrip('#'),0)
            elif op=='movt': regs[args[0]]=(regs.get(args[0],0)&65535)|(int(args[1].lstrip('#'),0)<<16)
            elif op=='mov' and args[1] in regs: regs[args[0]]=regs[args[1]]
            elif op=='add' and args[1]=='pc': regs[args[0]]=regs[args[0]]+ins.address+4
            elif op=='ldr' and len(args)==2 and args[1].startswith('['):
                base=args[1].strip('[]'); regs[args[0]]=word(regs[base])
            elif op in ('bl','blx'):
                value=string(regs.get('r1'))
                print(hex(ins.address), ins.op_str, value or '')
                for r in ('r0','r1','r2','r3'): regs.pop(r,None)
        except (KeyError,TypeError,ValueError):
            if args: regs.pop(args[0],None)
