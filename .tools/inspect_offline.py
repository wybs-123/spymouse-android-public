"""Read-only, symbol-annotated Thumb disassembly of the original iPad image."""
import sys, re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'.tools/unlock-validation'))
from capstone import Cs, CS_ARCH_ARM, CS_MODE_THUMB
data=(ROOT/'.tmp-ipad-native/Payload/SpyMouseHD.app/SpyMouseHD').read_bytes()
symbols={int(m[1],16):m[2] for line in (ROOT/'evidence/all-levels/ipad-symbols.txt').read_text().splitlines() if (m:=re.match(r'([0-9a-f]+) [tT] (.*)',line))}
for pair in sys.argv[1:]:
    start,end=(int(v,16) for v in pair.split(':'))
    for i in Cs(CS_ARCH_ARM,CS_MODE_THUMB).disasm(data[start-0x1000:end-0x1000],start):
        if i.address in symbols: print('\n'+symbols[i.address])
        annotation=''
        if i.mnemonic in ('bl','blx','b.w') and i.op_str.startswith('#'):
            annotation=symbols.get(int(i.op_str[1:],16),'')
        print(f'{i.address:08x} {i.bytes.hex():10} {i.mnemonic:8} {i.op_str:30} {annotation}')
