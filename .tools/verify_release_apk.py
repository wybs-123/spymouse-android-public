"""Verify final APK payload and executable sections against the accepted test build."""
import hashlib
import json
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APK = ROOT / 'artifacts/spy-mouse-3.0.2.apk'
TEST = ROOT / 'artifacts/spy-mouse-3.0.120-test.apk'
def sha(data): return hashlib.sha256(data).hexdigest()
def allocated_sections(elf):
    assert elf[:6] == b'\x7fELF\x02\x01'
    offset = struct.unpack_from('<Q', elf, 40)[0]
    size, count, strings_index = struct.unpack_from('<HHH', elf, 58)
    sections = [struct.unpack_from('<IIQQQQIIQQ', elf, offset + n * size) for n in range(count)]
    strings = sections[strings_index]
    names = elf[strings[4]:strings[4] + strings[5]]
    result = {}
    for section in sections:
        name_at, kind, flags, address, start, length, *_ = section
        if flags & 2:
            name = names[name_at:names.index(b'\0', name_at)].decode()
            result[name] = (address, length, flags, b'' if kind == 8 else elf[start:start + length])
    return result
with zipfile.ZipFile(APK) as release, zipfile.ZipFile(TEST) as test:
    ipa = release.read('assets/all-levels/iPad.ipa')
    assert sha(ipa) == '283e2024709f976668aa1096b6659edfc88257c6500751b41283780cc6d1ecdf'
    assert release.read('assets/all-levels/source.sha256').decode().strip() == sha(ipa)
    names = {n for n in test.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert names == {n for n in release.namelist() if n.startswith('assets/') and not n.endswith('/')}
    for name in names - {'assets/all-levels/iPad.ipa', 'assets/all-levels/source.sha256'}:
        assert release.read(name) == test.read(name), name
    native = release.read('lib/arm64-v8a/libtouchHLE.so')
    accepted = test.read('lib/arm64-v8a/libtouchHLE.so')
    assert sha(accepted) == '1c452e1e4443e12cf19f67b0c2f1aecb4e1eca9e6b0ee0b85d731919c23d41bf'
    assert allocated_sections(native) == allocated_sections(accepted), 'Runtime code/data changed'
badging = subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe', 'dump', 'badging', 'artifacts/spy-mouse-3.0.2.apk'], cwd=ROOT, encoding='utf-8')
for expected in ["name='com.ea.spymouse_na' versionCode='30002' versionName='3.0.2'", "application-label:'SPYmouse'", "native-code: 'arm64-v8a'"]:
    assert expected in badging
assert 'application-debuggable' not in badging
assert [line for line in badging.splitlines() if line.startswith('uses-permission:')] == ["uses-permission: name='android.permission.VIBRATE'"]
report = {'apk_sha256': sha(APK.read_bytes()), 'native_sha256': sha(native), 'ipa_sha256': sha(ipa),
          'native_allocated_sections_identical_to_30120': True, 'other_assets_identical_to_30120': True,
          'debuggable': False, 'device_installation': 'not performed'}
(ROOT / 'evidence/all-levels/302-apk-verification.json').write_text(json.dumps(report, indent=2), encoding='utf-8')
print(json.dumps(report, indent=2))
