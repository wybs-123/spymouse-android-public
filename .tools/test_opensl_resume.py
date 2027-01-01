"""Source lifetime regression for the actual bundled OpenSL backend.

This is a contract test, not an OpenSL device emulator. Real pause/resume must
also be checked on Android: old crash was start -> RingBuffer::reset(nullptr).
"""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'vendor/openal-soft/alc/backends/opensl.cpp'

def body(text, signature):
    start = text.index('{', text.index(signature))
    depth = 1
    for end in range(start + 1, len(text)):
        depth += (text[end] == '{') - (text[end] == '}')
        if depth == 0:
            return text[start + 1:end]
    raise AssertionError('unterminated function')

class OpenSLResume(unittest.TestCase):
    def test_stop_keeps_ring_for_start_and_latency_query(self):
        text = SOURCE.read_text()
        stop = body(text, 'void OpenSLPlayback::stop()')
        self.assertNotIn('mRing.reset()', stop,
            'pause destroys ring but resume calls start without backend reset')
        self.assertNotIn('mRing = nullptr', stop)
        for required in ['mThread.join()', 'SL_PLAYSTATE_STOPPED',
                         'VCALL0(bufferQueue,Clear)', 'RegisterCallback)(nullptr, nullptr)']:
            self.assertIn(required, stop)
        start = body(text, 'void OpenSLPlayback::start()')
        self.assertLess(start.index('mRing->reset()'), start.index('RegisterCallback'))

    def test_device_reconfiguration_still_replaces_buffer(self):
        reset = body(SOURCE.read_text(), 'bool OpenSLPlayback::reset()')
        self.assertIn('mRing = nullptr', reset)
        self.assertIn('mRing = RingBuffer::Create', reset)

    def test_resume_uses_start_without_implicit_reconfiguration(self):
        text = (ROOT / 'vendor/openal-soft/alc/alc.cpp').read_text()
        resume = body(text, 'ALC_API void ALC_APIENTRY alcDeviceResumeSOFT')
        self.assertIn('backend->start()', resume)
        self.assertNotIn('backend->reset()', resume)

if __name__ == '__main__':
    unittest.main(verbosity=2)
