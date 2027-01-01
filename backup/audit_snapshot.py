"""Inspect staged blobs without printing potential secrets. Not a full secret audit."""
import re
import subprocess
from pathlib import PurePosixPath

def git(*args):
    return subprocess.check_output(['git', *args])

patterns = [
    rb'-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----',
    rb'gh[pousr]_[A-Za-z0-9]{30,}',
    rb'github_pat_[A-Za-z0-9_]{40,}',
    rb'AKIA[A-Z0-9]{16}',
    rb'(?i)(?:password|passwd|api_key|access_token|storePassword|keyPassword)\s*[:=]\s*[\x22\x27][^\x22\x27\r\n]{8,}[\x22\x27]',
]
blocked = {'.ipa', '.apk', '.aab', '.keystore', '.jks', '.pfx', '.p12',
           '.dpapi', '.pem', '.key', '.exe', '.pdb', '.zip', '.log'}
findings = []
count = total = 0
for entry in git('ls-files', '--stage', '-z').split(b'\0'):
    if not entry:
        continue
    metadata, raw_path = entry.split(b'\t', 1)
    mode, oid, stage = metadata.split()
    path = raw_path.decode('utf-8')
    if stage != b'0':
        raise SystemExit('Unmerged index')
    if mode == b'160000':
        continue
    data = git('cat-file', 'blob', oid.decode())
    count += 1
    total += len(data)
    if PurePosixPath(path).suffix.lower() in blocked or len(data) > 50_000_000:
        findings.append((path, 'blocked file type or size'))
    if any(re.search(pattern, data) for pattern in patterns):
        findings.append((path, 'possible secret; manual review required'))
for path, reason in findings:
    print(f'{path}: {reason}')
print(f'Checked {count} blobs, {total} bytes; findings={len(findings)}')
raise SystemExit(bool(findings))
