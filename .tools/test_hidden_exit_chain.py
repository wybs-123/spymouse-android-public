"""Bounded original iPad instructions: special object -> secret completion -> unlock.

Does not run an entire level, modify an IPA, or touch device saves.
"""
import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'evidence/level-timer'))
from test_original_timer import machine,word,run_until,STATE,STACK,SCRATCH
from unicorn.arm_const import *

def producer():
    cases=0
    for kind in (0,243,244,245,246,247,248,255):
        u=machine(); obj=SCRATCH
        word(u,obj+8,kind)
        u.reg_write(UC_ARM_REG_R5,obj)
        u.reg_write(UC_ARM_REG_R8,STATE)
        u.reg_write(UC_ARM_REG_R10,1)
        u.mem_write(STATE+0x56,b'\0')
        end=run_until(u,0x1b4e20,{0x1b4e3e,0x1b4e6a})
        expected=244<=kind<=247
        assert end==(0x1b4e3e if expected else 0x1b4e6a)
        assert u.mem_read(STATE+0x56,1)==bytes([expected])
        cases+=1
    # Verify actual global used by the producer equals the LevelState global.
    u=machine()
    pointer_slot=0x1b4e0e+0x3b1c26
    assert int.from_bytes(u.mem_read(pointer_slot,4),'little')==STATE
    return cases

def unlock_scan():
    cases=0
    for secret_exit in (0,1):
        for secret_level in (0,1):
            for linked in (False,True):
                for already_unlocked in (0,1):
                    u=machine(); profile=SCRATCH; record=SCRATCH+0x1000
                    before=bytearray(0x168)
                    before[0x6f]=secret_level
                    before[0xf0]=already_unlocked
                    before[0xec]=0x5a
                    u.mem_write(record,bytes(before))
                    word(u,record+0xe4,7 if linked else -1)
                    word(u,record+0xe8,-1)
                    before=bytes(u.mem_read(record,0x168))
                    word(u,profile+0x1e0,1);word(u,profile+0x1e4,record)
                    word(u,STACK+0x10,profile);word(u,STACK+8,7);word(u,STACK+0xc,STATE)
                    u.mem_write(STATE+0x56,bytes([secret_exit]))
                    run_until(u,0x173898,{0x17390e})
                    expected=bytearray(before)
                    if linked and not already_unlocked:
                        expected[0xec]=int(secret_exit==secret_level)
                        if secret_exit==secret_level: expected[0xf0]=1
                    assert bytes(u.mem_read(record,0x168))==expected
                    cases+=1
    return cases

if __name__=='__main__':
    print('PASS:',producer(),'object-type cases;',unlock_scan(),'dependent-unlock cases')
