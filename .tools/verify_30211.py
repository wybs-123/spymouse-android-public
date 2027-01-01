"""Verify tmpfile candidate packaging; does not claim on-device acceptance."""
import hashlib
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
def sha(data):
    return hashlib.sha256(data).hexdigest()

def allocated_sections(elf):
    assert elf[:6] == b'\x7fELF\x02\x01'
    offset = struct.unpack_from('<Q', elf, 40)[0]
    size, count, _ = struct.unpack_from('<HHH', elf, 58)
    result = []
    for n in range(count):
        _, kind, flags, address, start, length, *_ = struct.unpack_from('<IIQQQQIIQQ', elf, offset + n * size)
        if flags & 2:
            result.append((address, length, flags, b'' if kind == 8 else elf[start:start + length]))
    return result

apk = ROOT / 'artifacts/spy-mouse-3.0.211-test.apk'
with zipfile.ZipFile(apk) as candidate, zipfile.ZipFile(ROOT / 'artifacts/spy-mouse-3.0.210-test.apk') as old:
    assets = {n for n in candidate.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert assets == {n for n in old.namelist() if n.startswith('assets/') and not n.endswith('/')}
    for name in assets:
        assert candidate.read(name) == old.read(name), name
    native = candidate.read('lib/arm64-v8a/libtouchHLE.so')
    assert native != old.read('lib/arm64-v8a/libtouchHLE.so')
    assert allocated_sections(native) == allocated_sections((ROOT / 'android/app/src/main/jniLibs/arm64-v8a/libtouchHLE.so').read_bytes())
    assert b'_tmpfile' in native
    assert {n.split('/')[1] for n in candidate.namelist() if n.startswith('lib/')} == {'arm64-v8a'}
    ipa = candidate.read('assets/all-levels/iPad.ipa')
    assert sha(ipa) == '876e01478d3bfe259f2890216ba6f9f2ce9fb6209cfd825a68d53f5b9fed8764'
    assert candidate.read('assets/all-levels/source.sha256').decode().strip() == sha(ipa)

badging = subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe', 'dump', 'badging', 'artifacts/spy-mouse-3.0.211-test.apk'], cwd=ROOT, encoding='utf-8')
for expected in ["name='com.ea.spymouse_test' versionCode='30041' versionName='3.0.211'", "application-label:'SPYmouseTest'", "native-code: 'arm64-v8a'"]:
    assert expected in badging, expected
assert [line for line in badging.splitlines() if line.startswith('uses-permission:')] == ["uses-permission: name='android.permission.VIBRATE'"]
print('APK SHA256:', sha(apk.read_bytes()))
print('Packaged native SHA256:', sha(native))
print('PASS: identity, ABI, permissions, new native allocated sections, tmpfile symbol, all assets unchanged')
