import unittest
from match_world_texture_trace import match_lines


class MatchTests(unittest.TestCase):
    def setUp(self):
        self.digest = 'a' * 40
        self.entry = dict(path='test.png', logical_size=[2, 3], replace=True,
                          candidate_upload_sha1={'straight_top_down': self.digest})

    def test_matches_content_and_size(self):
        rows = match_lines([f'texture-trace full size=2x3 sha1={self.digest}'], [self.entry])
        self.assertTrue(rows[0]['unique_asset'])

    def test_dimensions_alone_are_insufficient(self):
        rows = match_lines(['texture-trace full size=2x3 sha1=' + 'b'*40], [self.entry])
        self.assertFalse(rows[0]['unique_asset'])

    def test_same_hash_wrong_size_is_rejected(self):
        rows = match_lines([f'texture-trace full size=3x2 sha1={self.digest}'], [self.entry])
        self.assertFalse(rows[0]['unique_asset'])

    def test_ambiguous_asset_is_not_unique(self):
        other = dict(self.entry, path='other.png')
        rows = match_lines([f'texture-trace full size=2x3 sha1={self.digest}'], [self.entry, other])
        self.assertFalse(rows[0]['unique_asset'])

    def test_unhashed_and_subuploads_not_guessed(self):
        self.assertEqual(match_lines(['texture-trace full size=2x3 sha1=not-hashed',
                                      f'texture-trace sub size=2x3 sha1={self.digest}'], [self.entry]), [])


if __name__ == '__main__':
    unittest.main()
