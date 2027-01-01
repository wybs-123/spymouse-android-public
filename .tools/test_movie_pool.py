"""Structural regression for the host-driven movie event autorelease boundary."""
from pathlib import Path
import unittest

class MoviePoolTest(unittest.TestCase):
    def test_guest_teardown_can_reset_initial_playback_time(self):
        code=(Path(__file__).resolve().parents[1]/'src/frameworks/media_player/movie_player.rs').read_text(encoding='utf-8')
        self.assertIn('setInitialPlaybackTime:', code,
                      'Original iPad movie controller dealloc calls this setter with -1.0')
    def test_notifications_have_scoped_autorelease_pool(self):
        code=(Path(__file__).resolve().parents[1]/'src/frameworks/media_player/movie_player.rs').read_text(encoding='utf-8')
        dispatch=code.split('for (name_str, object) in notifs_to_run {',1)[1]
        self.assertIn('NSAutoreleasePool new',dispatch,
                      'Movie observers autorelease their controllers; a host event must drain those releases')
        self.assertLess(dispatch.index('NSAutoreleasePool new'),dispatch.index('postNotificationName:'))
        self.assertIn('pool drain',dispatch)
        self.assertLess(dispatch.index('postNotificationName:'),dispatch.index('pool drain'))

if __name__=='__main__': unittest.main()
