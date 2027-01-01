"""Compile the actual pure strftime formatter with a minimal tm fixture."""
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]

class DateFormatTests(unittest.TestCase):
    def test_actual_formatter(self):
        source = (ROOT/'src/libc/time.rs').read_text(encoding='utf-8')
        marker = 'fn format_tm_bytes('
        self.assertIn(marker, source, 'Formatter needs an isolated regression seam')
        start=source.index(marker); brace=source.index('{',start); depth=1; end=brace+1
        while depth:
            depth += (source[end]=='{')-(source[end]=='}'); end+=1
        function=source[start:end]
        fixture='''
#[allow(non_camel_case_types)]
struct tm {tm_mon:i32,tm_mday:i32,tm_year:i32,tm_hour:i32,tm_min:i32,tm_sec:i32,tm_wday:i32,tm_zone:*const u8}
fn sample()->tm {tm {tm_mon:9,tm_mday:14,tm_year:126,tm_hour:0,tm_min:5,tm_sec:9,tm_wday:3,tm_zone:std::ptr::null()}}
#[test] fn crash_format_x(){assert_eq!(format_tm_bytes(&sample(),b"%x"),b"10/14/26");}
#[test] fn leading_zero_and_leap_day(){let mut t=sample();t.tm_mon=1;t.tm_mday=29;t.tm_year=124;assert_eq!(format_tm_bytes(&t,b"%x"),b"02/29/24");}
#[test] fn century_boundary(){let mut t=sample();t.tm_year=99;assert_eq!(format_tm_bytes(&t,b"%x"),b"10/14/99");t.tm_year=100;assert_eq!(format_tm_bytes(&t,b"%x"),b"10/14/00");}
#[test] fn prior_formats(){assert_eq!(format_tm_bytes(&sample(),b"%Y-%m-%d %H:%M:%S %I %a %b"),b"2026-10-14 00:05:09 12 Wed Oct");}
#[test] fn surrounding_text(){assert_eq!(format_tm_bytes(&sample(),b"date: %x!"),b"date: 10/14/26!");}
'''
        with tempfile.TemporaryDirectory(prefix='spymouse-strftime-') as tmp:
            exe=Path(tmp)/'test.exe'
            # Negative control: the prior missing-x behavior must reproduce a
            # panic for the exact format recovered from the guest executable.
            without_x=function[:function.index("            b'x' => {")]+function[function.index("            b'm' => {"):]
            subprocess.run([str(Path.home() / '.cargo/bin/rustc.exe'),'--test','--edition=2021','-','-o',str(exe)],input=without_x+fixture,text=True,check=True)
            failed=subprocess.run([str(exe),'crash_format_x'],capture_output=True,text=True)
            self.assertNotEqual(failed.returncode,0)
            self.assertIn("Format character 'x'",failed.stdout)
            # Use a different executable: Windows can retain the just-exited
            # negative-control image briefly and reject overwriting it.
            exe=Path(tmp)/'fixed.exe'
            subprocess.run([str(Path.home() / '.cargo/bin/rustc.exe'),'--test','--edition=2021','-','-o',str(exe)],input=function+fixture,text=True,check=True)
            subprocess.run([str(exe)],check=True)

if __name__=='__main__':unittest.main()
