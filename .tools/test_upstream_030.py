"""Source-level merge guards; these do not replace device regression."""
import pathlib, re, subprocess, unittest
ROOT = pathlib.Path(__file__).resolve().parents[1]
def read(name): return (ROOT/name).read_text(encoding='utf-8')

class UpgradeTests(unittest.TestCase):
    def test_baseline(self):
        self.assertEqual(subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip(),
                         '8eb3418b3343bc1e3d1a330b55cb1d708a015721')
        self.assertIn('version = "0.3.0"',read('Cargo.toml'))

    def test_unique_objc_selectors_in_upstream_touched_files(self):
        files=subprocess.check_output(['git','diff','--name-only','backup/pre-upstream-030-20261014','v0.3.0'],cwd=ROOT,text=True).splitlines()
        for name in files:
            if not name.endswith('.rs') or not (ROOT/name).exists(): continue
            code=read(name)
            for block in code.split('@implementation ')[1:]:
                cls=block.splitlines()[0]
                block=block.split('@end',1)[0]
                found=set()
                for kind, signature in re.findall(r'^([+-])\s*\((?:[^()]|\([^()]*\))*\)([^{]+)\{',block,re.M):
                    labels=re.findall(r'(\w+):',signature)
                    selector=':'.join(labels)+':' if labels else signature.strip().split()[0]
                    key=(kind,selector)
                    self.assertNotIn(key,found,(name,cls,key))
                    found.add(key)

    def test_custom_paths_not_regressed(self):
        self.assertIn('required_size',read('src/libc/mach_o.rs'))
        self.assertIn('kAudioQueueProperty_HardwareCodecPolicy =>',read('src/frameworks/audio_toolbox/audio_queue.rs'))
        self.assertIn('kAudioQueueErr_InvalidDevice',read('src/frameworks/audio_toolbox/audio_queue.rs'))
        self.assertIn('fn CFReadStreamOpen',read('src/frameworks/cf_network.rs'))
        self.assertIn('runtime_host_imps',read('src/objc/methods.rs'))
        self.assertIn("b'x' =>",read('src/libc/time.rs'))
        self.assertEqual(read('src/frameworks/core_foundation.rs').count('const CONSTANTS:'),1)
        self.assertEqual(read('src/frameworks/foundation/ns_locale.rs').count('"_NSLocaleLanguageCode"'),1)

    def test_texture_and_orientation_updates(self):
        self.assertIn('size == 0 || pixels.is_null()',read('src/frameworks/opengles/gles_guest.rs'))
        self.assertIn('generate_device_orientation_notification(env)',read('src/frameworks/uikit/ui_application.rs'))
        self.assertIn('return (100, BatteryState::Full)',read('src/window.rs'))
        self.assertNotIn('android.permission.INTERNET',read('android/app/src/main/AndroidManifest.xml'))

if __name__=='__main__': unittest.main()
