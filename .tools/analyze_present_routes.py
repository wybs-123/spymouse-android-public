"""Read saved logs offline. No ADB, file writes, or claims of device speedup."""
import argparse
import json
import re
import statistics
from pathlib import Path

def analyze(text):
    routes = []
    for line in text.splitlines():
        match = re.search(r'present-route layer=(\S+) depth=(\d+) reason=(\w+)\s*(.*)', line)
        if match:
            routes.append(dict(layer=match[1], depth=int(match[2]), reason=match[3], details=match[4]))
    frames = [tuple(map(float, m)) for m in re.findall(
        r'EAGLContext .*? FPS: ([\d.]+); intervals=(\d+); frame_ms p50=([\d.]+) p95=([\d.]+) max=([\d.]+)', text)]
    result = dict(route_samples=routes, route_diagnostics_observed=bool(routes), fps_windows=len(frames),
        caveat='Bounded first-observation diagnostics, NOT route frequency. FPS windows may span scenes/loading; no A/B conclusion without matched scenes.')
    if frames:
        result['window_statistics'] = dict(fps_arithmetic_mean=statistics.mean(x[0] for x in frames),
            fps_min=min(x[0] for x in frames), fps_max=max(x[0] for x in frames),
            p50_ms_median=statistics.median(x[2] for x in frames),
            p95_ms_median=statistics.median(x[3] for x in frames),
            longest_frame_ms=max(x[4] for x in frames))
    return result

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('log', type=Path)
    args = parser.parse_args()
    print(json.dumps(analyze(args.log.read_text(encoding='utf-8', errors='replace')), ensure_ascii=False, indent=2))
