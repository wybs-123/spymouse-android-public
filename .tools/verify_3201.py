"""Validate 3.2.01 test APK identity, assets and freshly built runtime."""
import hashlib, struct, subprocess, zipfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(data): return hashlib.sha256(data).hexdigest()
def allocated(elf):
    assert elf[:6]==b'\x7fELF\x02\x01'
    offset=struct.unpack_from('<Q',elf,40)[0]
    size,count,_=struct.unpack_from('<HHH',elf,58)
    result=[]
    for n in range(count):
        _,kind,flags,address,start,length,*_=struct.unpack_from('<IIQQQQIIQQ',elf,offset+n*size)
        if flags&2: result.append((address,length,flags,b'' if kind==8 else elf[start:start+length]))
    return result
apk=ROOT/'artifacts/spy-mouse-3.2.01-test.apk'
with zipfile.ZipFile(apk) as z, zipfile.ZipFile(ROOT/'artifacts/spy-mouse-3.0.211-test.apk') as old:
    assets={n for n in z.namelist() if n.startswith('assets/') and not n.endswith('/')}
    assert assets=={n for n in old.namelist() if n.startswith('assets/') and not n.endswith('/')}
    for n in assets: assert z.read(n)==old.read(n),n
    ipa=z.read('assets/all-levels/iPad.ipa')
    assert sha(ipa)=='876e01478d3bfe259f2890216ba6f9f2ce9fb6209cfd825a68d53f5b9fed8764'
    native=z.read('lib/arm64-v8a/libtouchHLE.so')
    assert allocated(native)==allocated((ROOT/'android/app/src/main/jniLibs/arm64-v8a/libtouchHLE.so').read_bytes())
    assert allocated(native)==allocated(Path('C:/Users/Public/SpyMouseReverseTools/build-target/aarch64-linux-android/release/libtouchHLE.so').read_bytes())
    assert {n.split('/')[1] for n in z.namelist() if n.startswith('lib/')}=={'arm64-v8a'}
    for marker in (b'spy_hud_seconds',b'spy_offline_rate_app',b'_tmpfile'):
        assert marker in native,marker
    dex=b''.join(z.read(n) for n in z.namelist() if n.startswith('classes') and n.endswith('.dex'))
    for marker in (b'GoalPreview',b'GoalSidebar',b'OvershootInterpolator'):
        assert marker in dex,marker
badging=subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe','dump','badging',str(apk.relative_to(ROOT))],cwd=ROOT,encoding='utf-8')
for expected in ("name='com.ea.spymouse_test' versionCode='30201' versionName='3.2.01'", "application-label:'SPYmouseTest'", "native-code: 'arm64-v8a'"):
    assert expected in badging,expected
assert [s for s in badging.splitlines() if s.startswith('uses-permission:')]==["uses-permission: name='android.permission.VIBRATE'"]
assert 'application-icon-' in badging
print('APK SHA256:',sha(apk.read_bytes()))
print('Native SHA256:',sha(native))
print('PASS: identity, icon, ABI, permissions, unchanged test assets, fresh native, timer/rating hooks, Java classes')
