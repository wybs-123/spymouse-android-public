"""Check observed guest cleanup and audio context recovery after movie completion."""
import sys
from pathlib import Path

log = Path(sys.argv[1]).read_text(encoding='utf-8')
assert 'Movie diagnostic: Android completion received' in log, 'Movie completion not observed'
tail = log.split('Movie diagnostic: Android completion received',1)[1]
assert 'Panic at ' not in tail, 'Guest panicked after movie completion'
assert 'selector=moviePlayBackDidFinish:' in tail, 'Original movie observer was not called'
assert 'Movie initial playback time: -1' in tail, 'Original movie teardown reset was not observed'
assert 'Audio lifecycle: make current 0x' in tail, 'Guest did not restore an OpenAL context'
assert 'Audio lifecycle: process 0x' in tail, 'Guest did not resume the OpenAL context'
print('PASS: original observer, teardown reset and OpenAL context recovery observed without panic')
