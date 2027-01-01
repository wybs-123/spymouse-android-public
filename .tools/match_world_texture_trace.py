"""Match opt-in upload logs to candidate original-image fingerprints.

Only full RGBA8 content matches are reported; matching dimensions alone is
never sufficient. This tool never installs/replaces textures.
"""
import argparse
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]


def match_lines(lines, entries):
    lookup = {}
    for row in entries:
        for conversion, digest in row['candidate_upload_sha1'].items():
            lookup.setdefault((tuple(row['logical_size']), digest), []).append(
                dict(path=row['path'], conversion=conversion, replace=row['replace']))
    results = []
    for line in lines:
        if 'texture-trace full ' not in line:
            continue
        size = re.search(r'\bsize=(\d+)x(\d+)\b', line)
        digest = re.search(r'\bsha1=([a-f0-9]{40})\b', line)
        if not size or not digest:
            continue
        key = ((int(size[1]), int(size[2])), digest[1])
        candidates = lookup.get(key, [])
        results.append(dict(upload=line.strip(), candidates=candidates,
                            unique_asset=len({r['path'] for r in candidates}) == 1))
    return results


def main():
    p = argparse.ArgumentParser()
    p.add_argument('log', type=Path)
    args = p.parse_args()
    index = json.loads((ROOT / 'collaboration/doubao/clarity-worlds/Codex-texture-index-v3.json').read_text(encoding='utf-8'))
    rows = match_lines(args.log.read_text(encoding='utf-8', errors='replace').splitlines(), index['entries'])
    print(json.dumps(dict(full_hashed_uploads=len(rows),
                          matched_uploads=sum(r['unique_asset'] for r in rows),
                          note='Diagnostic candidate matches only; confirm UV, padding, subupdates and lifetime before replacement.',
                          results=rows), ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
