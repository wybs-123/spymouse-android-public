"""Explicit supplementary translations, not original official Chinese wording.

Only alters allowlisted title rows in the derived IPA. Keeps UTF-16 BOM,
line endings, row IDs, existing Chinese and every other ZIP entry unchanged.
"""
from pathlib import Path
import copy
import hashlib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ENTRY = 'Payload/SpyMouseHD.app/res/text/text_CH.txt'
SOURCE_HASH = '4457453edbe1cf44ff2530450903ccfbe3fb2efbde45b8e4a33e3e2173b6acf2'

def translated(original, english):
    assert hashlib.sha256(original).hexdigest() == SOURCE_HASH
    rows = original.decode('utf-16').splitlines(keepends=True)
    en = english.decode('utf-16').splitlines()
    pairs = [line.split('\t') for line in (ROOT/'.tools/level_names_zh.tsv').read_text(encoding='utf-8').splitlines()]
    mapping = dict(pairs)
    assert len(mapping) == len(pairs) == 85
    changes = []
    for index in list(range(926, 1030)) + [1878]:
        old = rows[index].rstrip('\r\n')
        if any('\u4e00' <= c <= '\u9fff' for c in old):
            continue
        assert en[index] in mapping, (index, en[index])
        new = mapping[en[index]]
        assert new and not any(c in new for c in '\t\r\n')
        assert any('\u4e00' <= c <= '\u9fff' for c in new)
        rows[index] = new + rows[index][len(old):]
        changes.append(index)
    assert len(changes) == 86
    result = ''.join(rows).encode('utf-16')
    before = original.decode('utf-16').splitlines(keepends=True)
    after = result.decode('utf-16').splitlines(keepends=True)
    assert len(before) == len(after) == 1899
    assert [i for i in range(len(before)) if before[i] != after[i]] == changes
    return result

def original_and_translation():
    with zipfile.ZipFile(ROOT.parent/'SPYmouseHD 1.1.1.ipa') as source:
        original = source.read(ENTRY)
        return original, translated(original, source.read(ENTRY.replace('_CH', '_EN')))

def main():
    original, replacement = original_and_translation()
    path = ROOT/'.tools/all-levels-assets/all-levels/iPad.ipa'
    with zipfile.ZipFile(path) as archive:
        entries = [(copy.copy(info), archive.read(info.filename)) for info in archive.infolist()]
    assert dict((i.filename, b) for i,b in entries)[ENTRY] in (original, replacement)
    temp = path.with_suffix('.titles.tmp')
    with zipfile.ZipFile(temp, 'w') as archive:
        for info, data in entries:
            archive.writestr(info, replacement if info.filename == ENTRY else data)
    with zipfile.ZipFile(temp) as archive:
        assert archive.namelist() == [i.filename for i,_ in entries]
        for info,data in entries:
            assert archive.read(info.filename) == (replacement if info.filename == ENTRY else data)
    temp.replace(path)
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    path.with_name('source.sha256').write_text(digest+'\n', encoding='utf-8')
    print('86 title rows translated; 1813 other rows and all other IPA entries unchanged')
    print('IPA SHA256', digest)
    print('Chinese table SHA256', hashlib.sha256(replacement).hexdigest())

if __name__ == '__main__':
    main()
