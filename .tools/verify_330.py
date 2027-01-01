"""Verify 3.3.0 production identity, payload and current native build (not gameplay)."""
import hashlib
import json
import struct
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
APK = ROOT / 'artifacts/spy-mouse-3.3.0.apk'
PRODUCTION = ROOT / 'artifacts/spy-mouse-3.2.0.apk'
UI_TEST = ROOT / 'artifacts/spy-mouse-3.2.01-test.apk'
TOOLS = Path('C:/Android/Sdk/build-tools/34.0.0')
EXPECTED_IPA = '57f166f52207d6d150b5fd3ebb0ce8850b70a30ca304bc320822f499c1bcf67a'


def sha(data):
    return hashlib.sha256(data).hexdigest()


def allocated(elf):
    assert elf[:6] == b'\x7fELF\x02\x01'
    assert struct.unpack_from('<H', elf, 18)[0] == 183  # AArch64
    offset = struct.unpack_from('<Q', elf, 40)[0]
    size, count, _ = struct.unpack_from('<HHH', elf, 58)
    result = []
    for index in range(count):
        _, kind, flags, address, start, length, *_ = struct.unpack_from(
            '<IIQQQQIIQQ', elf, offset + index * size)
        if flags & 2:
            result.append((address, length, flags,
                           b'' if kind == 8 else elf[start:start + length]))
    return result


with zipfile.ZipFile(APK) as current, zipfile.ZipFile(PRODUCTION) as old, zipfile.ZipFile(UI_TEST) as test:
    assets = {n for n in current.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert assets == {n for n in old.namelist() if n.startswith('assets/') and not n.endswith('/')}
    for name in assets:
        assert current.read(name) == old.read(name), name
    ipa = current.read('assets/all-levels/iPad.ipa')
    assert sha(ipa) == EXPECTED_IPA
    assert current.read('assets/all-levels/source.sha256').decode().strip() == EXPECTED_IPA
    assert {n.split('/')[1] for n in current.namelist() if n.startswith('lib/')} == {'arm64-v8a'}
    native = current.read('lib/arm64-v8a/libtouchHLE.so')
    for path in (
        ROOT / 'android/app/src/main/jniLibs/arm64-v8a/libtouchHLE.so',
        Path('C:/Users/Public/SpyMouseReverseTools/build-target/aarch64-linux-android/release/libtouchHLE.so'),
    ):
        assert allocated(native) == allocated(path.read_bytes()), str(path)
    assert allocated(native) == allocated(test.read('lib/arm64-v8a/libtouchHLE.so'))
    for marker in (b'spy_hud_seconds', b'spy_offline_rate_app', b'_tmpfile'):
        assert marker in native, marker
    dex = b''.join(current.read(n) for n in current.namelist()
                   if n.startswith('classes') and n.endswith('.dex'))
    for marker in (b'GoalPreview', b'GoalSidebar', b'OvershootInterpolator'):
        assert marker in dex, marker

badging = subprocess.check_output(
    [str(TOOLS / 'aapt.exe'), 'dump', 'badging', str(APK.relative_to(ROOT))],
    cwd=ROOT, encoding='utf-8')
for expected in ("name='com.ea.spymouse_na' versionCode='30300' versionName='3.3.0'",
                 "application-label:'SPYmouse'", "native-code: 'arm64-v8a'"):
    assert expected in badging, expected
assert 'application-debuggable' not in badging
assert 'application-icon-' in badging
assert [line for line in badging.splitlines() if line.startswith('uses-permission:')] == [
    "uses-permission: name='android.permission.VIBRATE'"]
config = (ROOT / 'android/app/build/generated/source/buildConfig/release/org/touchhle/android/BuildConfig.java').read_text()
for expected in ('SPY_MOUSE_ALL_LEVELS = false', 'SPY_MOUSE_HIDDEN_ROUTES = false',
                 'SPY_MOUSE_BUNDLED = true', 'DEBUG = false'):
    assert expected in config, expected

report = {
    'apk_sha256': sha(APK.read_bytes()), 'native_sha256': sha(native), 'ipa_sha256': sha(ipa),
    'identity': 'SPYmouse / com.ea.spymouse_na / 3.3.0 / 30300',
    'abi': ['arm64-v8a'], 'permissions': ['android.permission.VIBRATE'],
    'debuggable': False, 'test_unlocks': False, 'hidden_route_diagnostics': False,
    'all_assets_equal_320_production': True,
    'native_allocated_sections_equal_3201_ui_test_and_current_build': True,
    'device_installation': 'not performed', 'device_regression': 'not performed',
}
(ROOT / 'evidence/all-levels/330-apk-verification.json').write_text(
    json.dumps(report, indent=2) + '\n', encoding='utf-8')
print(json.dumps(report, indent=2))
