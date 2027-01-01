"""Verify the signed 3.4.0 release against the accepted 3.3.18 HD test payload."""
import hashlib, json, struct, subprocess, zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APK = ROOT / 'artifacts/spy-mouse-3.4.0.apk'
def sha(data): return hashlib.sha256(data).hexdigest()
def allocated(elf):
    assert elf[:6] == b'\x7fELF\x02\x01'
    offset = struct.unpack_from('<Q', elf, 40)[0]
    size, count, strings_index = struct.unpack_from('<HHH', elf, 58)
    sections = [struct.unpack_from('<IIQQQQIIQQ', elf, offset+n*size) for n in range(count)]
    strings = sections[strings_index]
    names = elf[strings[4]:strings[4]+strings[5]]
    result = {}
    for name_at, kind, flags, address, start, length, *_ in sections:
        if flags & 2:
            name = names[name_at:names.index(b'\0',name_at)].decode()
            result[name] = (address,length,flags,b'' if kind == 8 else elf[start:start+length])
    return result

with zipfile.ZipFile(APK) as release, zipfile.ZipFile(ROOT/'artifacts/spy-mouse-3.3.18-test.apk') as test:
    assets = lambda z: {n for n in z.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert assets(release) == assets(test)
    for name in assets(test)-{'assets/all-levels/iPad.ipa','assets/all-levels/source.sha256'}:
        assert release.read(name) == test.read(name), name
    ipa = release.read('assets/all-levels/iPad.ipa')
    expected = json.loads((ROOT/'evidence/all-levels/340-release-ipa.json').read_text())
    assert sha(ipa) == expected['ipa_sha256']
    assert release.read('assets/all-levels/source.sha256').decode().strip() == sha(ipa)
    native = release.read('lib/arm64-v8a/libtouchHLE.so')
    assert allocated(native) == allocated(test.read('lib/arm64-v8a/libtouchHLE.so'))
    assert {n.split('/')[1] for n in release.namelist() if n.startswith('lib/')} == {'arm64-v8a'}
badging = subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe','dump','badging',str(APK.relative_to(ROOT))],cwd=ROOT,encoding='utf-8')
for expected in ["name='com.ea.spymouse_na' versionCode='30400' versionName='3.4.0'", "application-label:'SPYmouse'", "native-code: 'arm64-v8a'"]:
    assert expected in badging, expected
assert 'application-debuggable' not in badging
assert "application-icon-" in badging
assert [x for x in badging.splitlines() if x.startswith('uses-permission:')] == ["uses-permission: name='android.permission.VIBRATE'"]
config = (ROOT/'android/app/build/generated/source/buildConfig/release/org/touchhle/android/BuildConfig.java').read_text()
for expected in ['SPY_MOUSE_ALL_LEVELS = false','SPY_MOUSE_HIDDEN_ROUTES = false','SPY_MOUSE_BUNDLED = true','DEBUG = false']:
    assert expected in config, expected
report = dict(version='3.4.0', version_code=30400, apk_sha256=sha(APK.read_bytes()), apk_bytes=APK.stat().st_size,
              ipa_sha256=sha(ipa), native_allocated_sections_equal_3318=True,
              assets_except_ipa_equal_3318=True, test_unlock_currency_patches_removed=True,
              debuggable=False, device_installation='not performed',
              known_limitations='No controlled loading speed A/B; duplicate skip not observed in 3.3.18 device log.')
(ROOT/'evidence/all-levels/340-apk-verification.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(json.dumps(report,indent=2))
