"""Release payload verification against the previous production and current test."""
import hashlib
import argparse
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
def sha(data):
    return hashlib.sha256(data).hexdigest()

def sections(elf):
    assert elf[:6] == b'\x7fELF\x02\x01'
    offset = struct.unpack_from('<Q', elf, 40)[0]
    size, count, _ = struct.unpack_from('<HHH', elf, 58)
    result = []
    for n in range(count):
        _, kind, flags, address, start, length, *_ = struct.unpack_from('<IIQQQQIIQQ', elf, offset+n*size)
        if flags & 2:
            result.append((address, length, flags, b'' if kind == 8 else elf[start:start+length]))
    return result

parser = argparse.ArgumentParser()
parser.add_argument('--version', choices=['3.1.0', '3.2.0'], default='3.1.0')
version = parser.parse_args().version
code = '30100' if version == '3.1.0' else '30200'
apk = ROOT / f'artifacts/spy-mouse-{version}.apk'
with zipfile.ZipFile(apk) as release, zipfile.ZipFile(ROOT/'artifacts/spy-mouse-3.0.211-test.apk') as test, zipfile.ZipFile(ROOT/'artifacts/spy-mouse-3.0.3.apk') as old:
    ipa = release.read('assets/all-levels/iPad.ipa')
    assert sha(ipa) == '57f166f52207d6d150b5fd3ebb0ce8850b70a30ca304bc320822f499c1bcf67a'
    assert ipa == old.read('assets/all-levels/iPad.ipa')
    assert release.read('assets/all-levels/source.sha256').decode().strip() == sha(ipa)
    assets = {n for n in release.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert assets == {n for n in test.namelist() if n.startswith('assets/') and not n.endswith('/')}
    for name in assets - {'assets/all-levels/iPad.ipa', 'assets/all-levels/source.sha256'}:
        assert release.read(name) == test.read(name), name
    native = release.read('lib/arm64-v8a/libtouchHLE.so')
    if version == '3.1.0':
        assert sections(native) == sections(test.read('lib/arm64-v8a/libtouchHLE.so'))
    else:
        assert sections(native) != sections(test.read('lib/arm64-v8a/libtouchHLE.so'))
        assert b'spy_offline_rate_app' in native
    assert sections(native) == sections((ROOT/'android/app/src/main/jniLibs/arm64-v8a/libtouchHLE.so').read_bytes())
    assert b'_tmpfile' in native
    assert {n.split('/')[1] for n in release.namelist() if n.startswith('lib/')} == {'arm64-v8a'}
badging = subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe','dump','badging',f'artifacts/spy-mouse-{version}.apk'],cwd=ROOT,encoding='utf-8')
for expected in [f"name='com.ea.spymouse_na' versionCode='{code}' versionName='{version}'", "application-label:'SPYmouse'", "native-code: 'arm64-v8a'"]:
    assert expected in badging, expected
assert 'application-debuggable' not in badging
assert [x for x in badging.splitlines() if x.startswith('uses-permission:')] == ["uses-permission: name='android.permission.VIBRATE'"]
print('APK SHA256:',sha(apk.read_bytes()))
print('Native SHA256:',sha(native))
print('PASS: production identity, non-debuggable, ABI, permissions, production IPA, unchanged assets, runtime matches build input; version', version)
