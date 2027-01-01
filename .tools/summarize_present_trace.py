"""Summarize v1 Rust Debug event captures. CPU wall-clock, not GPU timings."""
import argparse
import collections
import json
import math
import re
from pathlib import Path


def stats(values):
    if not values:
        return {"count": 0}
    values = sorted(values)
    return {"count": len(values), "p50_ms": values[math.ceil(len(values)*.50)-1]/1000,
            "p95_ms": values[math.ceil(len(values)*.95)-1]/1000,
            "max_ms": values[-1]/1000}


def summarize(text):
    groups = collections.defaultdict(list)
    paths = collections.Counter()
    crossed = missing = invalid = 0
    dropped = 0
    exports = 0
    for line in text.splitlines():
        if line.startswith('batch '):
            exports += 1
            dropped = max(dropped, int(line.split('=')[1]))
            continue
        if not line.startswith('Event '):
            continue
        at = int(re.search(r'at_us: (\d+)', line)[1])
        state = re.search(r'state: (\w+)', line)[1]
        path = re.search(r'path: Some\((\w+)\)', line)
        if path is None:
            continue
        path = path[1]
        stream = re.search(r'thread: (\d+), context: (\d+)', line)
        if stream is None:
            invalid += 1
            continue
        label = f'{state}/{path}/thread{stream[1]}/context{stream[2]}'
        if 'crossed_state: true' in line:
            crossed += 1
            # Kept separately; do not silently treat resumed intervals as in-game.
            label = 'cross-state/' + label
        if 'data: Enter' in line:
            paths[path] += 1
            interval = re.search(r'interval_us: Some\((\d+)\)', line)
            if interval:
                groups[label+'/entry_interval'].append(int(interval[1]))
            else:
                missing += 1
        elif 'data: Return' in line:
            groups[label+'/present_duration'].append(int(re.search(r'duration_us: (\d+)',line)[1]))
        elif 'data: Span' in line:
            kind = re.search(r'kind: (\w+)',line)[1]
            start = int(re.search(r'start_us: (\d+)',line)[1])
            if start > at:
                invalid += 1
                continue
            groups[label+'/'+kind].append(at-start)
    return dict(paths=paths, exported_batches=exports, dropped_total=dropped,
                cross_state_events=crossed, first_or_invalid_intervals=missing,
                invalid_events=invalid, groups={k:stats(v) for k,v in groups.items()},
                caveats=['CPU wall-clock only; no GPU attribution.',
                         'HostSwap includes SDL locking and eglSwapBuffers.',
                         'ReadPixels spans include read_renderbuffer setup/teardown.',
                         'Batch file I/O affects later intervals; trace-on/off comparison required.',
                         'Foreground does not identify gameplay versus menus; use screenshots.',
                         'EAGL entry is after drawable lookup, compositor entry after due check.'])


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('trace',type=Path)
    parser.add_argument('--output',type=Path)
    args = parser.parse_args()
    result=json.dumps(summarize(args.trace.read_text(encoding='utf-8')),ensure_ascii=False,indent=2)
    if args.output:
        args.output.write_text(result,encoding='utf-8')
    print(result)
