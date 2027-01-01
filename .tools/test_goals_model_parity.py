"""Differential check: real Rust model versus bounded original Thumb rules.

Original external metric/string libraries are stubbed, not device gameplay.
"""
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'evidence/level-goals'))
import test_original_goals as original


def main():
    driver = ROOT / '.tools/goals-model-driver.exe'
    subprocess.run(['rustc', '--edition=2021', str(ROOT / '.tools/goals_model_driver.rs'),
                    '-o', str(driver)], check=True)
    cases = []
    for kind in range(30):
        if kind == 15:
            continue  # all-crumbs reads scene/map, deliberately not mirrored
        for threshold in (0, 1, 3):
            for value in (0, 1, 2, 3, 4):
                cases.append((kind, threshold, -1, 0, value*1000, value, value))
    for elapsed in (0, 999, 1000, 60999, 61000):
        cases.append((8, 60, -1, 0, elapsed, 0, 0))
    for first in (8, 9):
        for second in (0, 8, 11):
            for elapsed in (0, 2000):
                for score in (0, 2):
                    for metric in (0, 2):
                        cases.append((first, 1, second, 1, elapsed, score, metric))
    payload = '\n'.join(' '.join(map(str, row)) for row in cases) + '\n'
    actual = subprocess.run([str(driver)], input=payload, text=True,
                            capture_output=True, check=True).stdout.splitlines()
    assert len(actual) == len(cases)
    for row, result in zip(cases, actual):
        kind, threshold, second, second_threshold, elapsed, score, metric = row
        expected, _, _ = original.goal_case(kind, threshold, metric,
            second=second, second_threshold=second_threshold, elapsed=elapsed, score=score)
        assert int(result) == int(bool(expected)), (row, result, expected)
    source = (ROOT / 'src/spymouse_goals.rs').read_text(encoding='utf-8')
    table = source.split('const METRICS: [&str; 30] = [', 1)[1].split('];', 1)[0]
    metrics = re.findall(r'"([^"]*)"', table)
    assert len(metrics) == 30
    for kind, _, _, requested, _, _ in original.names_and_rules():
        assert metrics[kind] == (requested[0] if requested else ''), (kind, requested)
    print(f'PASS: {len(cases)} production Rust/original Thumb rule comparisons; 30 metric mappings')


if __name__ == '__main__':
    main()
