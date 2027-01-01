"""Verify package identities and distinguish historical matches from live QA."""
from pathlib import Path
import hashlib, json, re, subprocess, zipfile, sys
version=sys.argv[1] if len(sys.argv)>1 else '3.3.16'
assert version in ('3.3.16','3.3.17','3.3.18')
version_code={'3.3.16':30316,'3.3.17':30317,'3.3.18':30318}[version]
ROOT=Path(__file__).resolve().parents[1]
report=json.loads((ROOT/'collaboration/doubao/clarity-worlds/Codex-batch-integration.json').read_text(encoding='utf-8'))
seen=set()
for directory in ('evidence/clarity-336','evidence/upstream-030-20261014'):
    for p in (ROOT/directory).rglob('*'):
        if p.suffix in ('.txt','.log'):
            seen.update(re.findall(r'size=(\d+)x(\d+).*?format=0x(190[78]).*?sha1=([a-f0-9]{40})',p.read_text(encoding='utf-8',errors='replace')))
for row in report['entries']:
    row['historical_upload_match']=any((str(v['width']),str(v['height']),'1907' if v['channels']==3 else '1908',v['sha1']) in seen for v in row['fingerprints'])
output=ROOT/'evidence/upstream-030-20261014/HD-BATCH-3316.json'
output.write_text(json.dumps(report,ensure_ascii=False,indent=2),encoding='utf-8')
print('Historical original upload matches:',sum(r['historical_upload_match'] for r in report['entries']),'of',len(report['entries']))
print('Unobserved:',[r['path'] for r in report['entries'] if not r['historical_upload_match']])
apk=ROOT/f'artifacts/spy-mouse-{version}-test.apk'
if not apk.exists():
    print('Package not built yet; historical audit only.')
    raise SystemExit(0)
with zipfile.ZipFile(apk) as new, zipfile.ZipFile(ROOT/'artifacts/spy-mouse-3.3.15-test.apk') as old:
    assets=lambda z:{n for n in z.namelist() if n.startswith('assets/') and not n.endswith('/')}
    extra={f"assets/world-batch-hd/{r['path']}" for r in report['entries']}
    removed={f'assets/clarity-preview/{n}-hd.png' for n in ('btn_play','btn_play_over','btn_back','btn_back_over')}
    assert assets(new)==(assets(old)-removed)|extra
    for name in assets(old)-removed: assert new.read(name)==old.read(name),name
    for row in report['entries']:
        assert hashlib.sha256(new.read('assets/world-batch-hd/'+row['path'])).hexdigest()==row['sha256']
    native='lib/arm64-v8a/libtouchHLE.so'
    assert new.read(native)==(ROOT/'android/app/src/main/jniLibs/arm64-v8a/libtouchHLE.so').read_bytes()
    assert new.read(native)!=old.read(native)
    assert {n.split('/')[1] for n in new.namelist() if n.startswith('lib/')}=={'arm64-v8a'}
badging=subprocess.check_output(['C:/Android/Sdk/build-tools/34.0.0/aapt.exe','dump','badging',str(apk.relative_to(ROOT))],cwd=ROOT,encoding='utf-8')
for expected in [f"name='com.ea.spymouse_test' versionCode='{version_code}' versionName='{version}'","application-label:'SPYmouseTest'","native-code: 'arm64-v8a'"]:
    assert expected in badging,expected
assert [x for x in badging.splitlines() if x.startswith('uses-permission:')]==["uses-permission: name='android.permission.VIBRATE'"]
print('PASS: exact asset delta, original IPA unchanged, new native, test identity, arm64, offline permissions.')
print('APK bytes',apk.stat().st_size,'sha256',hashlib.sha256(apk.read_bytes()).hexdigest())
