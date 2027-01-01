import unittest
from analyze_present_routes import analyze

class Report(unittest.TestCase):
    def test_missing_diagnostics_is_not_fast_path_evidence(self):
        result = analyze('ordinary log')
        self.assertFalse(result['route_diagnostics_observed'])
        self.assertEqual(result['fps_windows'], 0)
    def test_rejection_keeps_geometry_and_depth(self):
        result = analyze('touchHLE: present-route layer=0x123 depth=2 reason=Transform bounds=test transform=test')
        row = result['route_samples'][0]
        self.assertEqual((row['layer'], row['depth'], row['reason']), ('0x123', 2, 'Transform'))
        self.assertIn('bounds=test', row['details'])
    def test_guest_samples_only_and_stalls_retained(self):
        line = ' FPS: 30.00; intervals=30; frame_ms p50=33.3 p95=40.0 max=500.0'
        result = analyze('EAGLContext 0x1' + line + '\nCore Animation compositor' + line)
        self.assertEqual(result['fps_windows'], 1)
        self.assertEqual(result['window_statistics']['longest_frame_ms'], 500)

if __name__ == '__main__': unittest.main()
