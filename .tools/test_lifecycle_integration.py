"""Source integration guards; paired with real Android process-retention tests."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]

class LifecycleIntegration(unittest.TestCase):
    def test_sdl_pause_mode_is_selected_before_video_initialization(self):
        s=(ROOT/'src/window.rs').read_text()
        self.assertLess(s.index('sdl2::hint::set("SDL_ANDROID_BLOCK_ON_PAUSE", "0")'), s.index('sdl_ctx.video()'))

    def test_guest_suspend_wait_resume_without_termination(self):
        s=(ROOT/'src/frameworks/uikit/ui_application.rs').read_text()
        self.assertIn('pub(super) fn suspend_until_foreground',s)
        body=s.split('pub(super) fn suspend_until_foreground',1)[1].split('/// Tell the app',1)[0]
        for name in ['applicationWillResignActive:', 'applicationDidEnterBackground:',
                     'applicationWillEnterForeground:', 'applicationDidBecomeActive:',
                     'on_parent_stack_in_coroutine', 'pause_host_audio_devices',
                     'resume_host_audio_devices', 'cancel_all_touches']:
            self.assertIn(name,body)
        self.assertNotIn('applicationWillTerminate:',body)

    def test_foreground_is_an_event_polling_barrier(self):
        s=(ROOT/'src/window.rs').read_text()
        self.assertIn('E::AppDidEnterForeground',s)
        self.assertIn('wait_for_foreground',s)
        self.assertIn('finish_resume',s)

    def test_touch_cancel_does_not_synthesize_a_button_click(self):
        s=(ROOT/'src/frameworks/uikit/ui_touch.rs').read_text()
        self.assertIn('pub(super) fn cancel_all_touches',s)
        body=s.split('pub(super) fn cancel_all_touches',1)[1].split('///',1)[0]
        self.assertIn('touchesCancelled:',body)
        self.assertIn('object_has_method_named',body)
        self.assertNotIn('touchesEnded:',body)

if __name__ == '__main__': unittest.main()
