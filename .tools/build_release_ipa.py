"""Remove test unlock/currency patches; preserve approved compatibility and translations."""
import copy
import argparse
import hashlib
import json
import zipfile
from pathlib import Path
from build_all_levels_ipa import SOURCE, ENTRY, EXPECTED, branch_w, machine_tests
from prepare_level_names import ENTRY as TITLE_ENTRY, original_and_translation

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser()
parser.add_argument('--report', default='303-release-ipa.json')
args = parser.parse_args()
assert Path(args.report).name == args.report and args.report.endswith('.json')
TEST = ROOT / '.tools/all-levels-assets/all-levels/iPad.ipa'
OUT = ROOT / '.tools/release-assets/all-levels'
test_digest = hashlib.sha256(TEST.read_bytes()).hexdigest()
assert test_digest in ('daa9a747c457195e7a607b69e05629436e56209a2781782148364697cc37d40b',
                       '756d76e0a67fcacccba99734748dba22b3d08ba083faa08b7ee2e0ecdbc405bb',
                       '876e01478d3bfe259f2890216ba6f9f2ce9fb6209cfd825a68d53f5b9fed8764')
with zipfile.ZipFile(SOURCE) as original_zip, zipfile.ZipFile(TEST) as test_zip:
    original = original_zip.read(ENTRY)
    assert hashlib.sha256(original).hexdigest() == EXPECTED
    test = test_zip.read(ENTRY)
    release = bytearray(test)
    unlocks = [
        (0x3000, bytes.fromhex('01 fb 02 00 01 22 80 f8 ed 20 80 f8 f0 20 80 bd')),
        (0x171d0a, branch_w(0x171d0a, 0x3000)),
        (0x172068, bytes.fromhex('00 20')),
        (0x171ec4, bytes.fromhex('00 20')),
    ]
    if test_digest != 'daa9a747c457195e7a607b69e05629436e56209a2781782148364697cc37d40b':
        unlocks += [(0x221168, bytes.fromhex('004870479f860100')),
                    (0x2211c4, bytes.fromhex('01207047'))]
    for address, expected in unlocks:
        offset = address - 0x1000
        assert release[offset:offset + len(expected)] == expected
        release[offset:offset + len(expected)] = original[offset:offset + len(expected)]
    # No other executable differences are allowed beyond three approved game adaptations.
    compatibility = [
        (0x1621f4, bytes.fromhex('01 22 00 bf')),
        (0x283d14, bytes.fromhex('01 21 80 f8 74 10 70 47')),
        (0xfe19e, bytes.fromhex('00 bf 00 bf')),
    ]
    wanted = bytearray(original)
    for address, value in compatibility:
        wanted[address - 0x1000:address - 0x1000 + len(value)] = value
    assert release == wanted, 'Unexpected executable changes'
    # The first image must retain original locked-level and medal behavior.
    cases = machine_tests(release, test)
    OUT.mkdir(parents=True, exist_ok=True)
    output = OUT / 'iPad.ipa'
    assert original_zip.namelist() == test_zip.namelist()
    title_original, title_translated = original_and_translation()
    title_data = test_zip.read(TITLE_ENTRY)
    assert title_data in (title_original, title_translated)
    with zipfile.ZipFile(output, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=6) as target:
        for info in test_zip.infolist():
            data = test_zip.read(info.filename)
            if info.filename == ENTRY:
                data = bytes(release)
            elif info.filename == TITLE_ENTRY:
                assert data == title_data
            else:
                assert data == original_zip.read(info.filename), info.filename
            target.writestr(copy.copy(info), data)
    with zipfile.ZipFile(output) as verify:
        for name in original_zip.namelist():
            assert verify.read(name) == (bytes(release) if name == ENTRY else
                                         title_data if name == TITLE_ENTRY else original_zip.read(name))
digest = hashlib.sha256(output.read_bytes()).hexdigest()
(OUT / 'source.sha256').write_text(digest + '\n', encoding='utf-8')
report = {'ipa_sha256': digest, 'machine_cases': cases, 'removed_test_patches': [hex(a) for a, _ in unlocks],
          'retained_compatibility_patches': [hex(a) for a, _ in compatibility],
          'translated_title_table': title_data != title_original,
          'all_other_non_executable_entries_equal_original': True}
(ROOT / 'evidence/all-levels' / args.report).write_text(json.dumps(report, indent=2), encoding='utf-8')
print(json.dumps(report, indent=2))
