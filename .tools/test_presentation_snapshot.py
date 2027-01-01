"""Compile the actual snapshot method with lightweight field-type stubs.

This exercises ownership and metadata, not Android/GPU rendering.
"""
from pathlib import Path
import subprocess
import unittest
ROOT = Path(__file__).resolve().parents[1]

class Snapshot(unittest.TestCase):
    def test_real_snapshot_preserves_metadata_without_pixel_copy(self):
        source = (ROOT/'src/frameworks/core_animation/ca_layer.rs').read_text(encoding='utf-8')
        struct = source.split('pub(super) struct CALayerHostObject {',1)[1].split('impl HostObject',1)[0]
        method = source.split('pub(super) fn presentation_snapshot',1)[1].split('    /// Internal helper method:',1)[0]
        rust = '''#![allow(dead_code, non_camel_case_types)]
use std::collections::{HashMap, HashSet};
type id=u32; type CGRect=[f32;4]; type CGPoint=[f32;2];
type CGAffineTransform=[f32;6]; type CGColorHostObject=[f32;4];
type CGFloat=f32; type CGContextRef=u32;
mod gles { pub mod gles11_raw { pub mod types { pub type GLuint=u32; } } }
#[derive(Clone, Default, Debug, PartialEq)]
struct CALayerHostObject {
''' + struct.replace('pub(super)', 'pub') + '\nimpl CALayerHostObject { fn presentation_snapshot' + method + '}\n' + '''
#[test] fn metadata_and_pixel_ownership() {
    let mut original=CALayerHostObject::default();
    original.bounds=[1.,2.,3.,4.]; original.opacity=0.37;
    original.sublayers=vec![1,2]; original.contents=42;
    original.animations.insert("opacity".into(),7);
    original.anonymous_animations.insert(8);
    original.presented_pixels=Some((vec![19;2048*1536*4],2048,1536));
    let ptr=original.presented_pixels.as_ref().unwrap().0.as_ptr();
    let mut snapshot=original.presentation_snapshot();
    let p=snapshot.presented_pixels.as_ref().unwrap();
    assert!(p.0.is_empty()); assert_eq!(p.0.capacity(),0);
    assert_eq!((p.1,p.2),(2048,1536));
    assert_eq!(ptr,original.presented_pixels.as_ref().unwrap().0.as_ptr());
    assert_eq!(original.presented_pixels.as_ref().unwrap().0.len(),2048*1536*4);
    let mut expected=original.clone(); expected.presented_pixels=Some((Vec::new(),2048,1536));
    assert_eq!(snapshot,expected);
    snapshot.sublayers.clear(); snapshot.animations.clear(); snapshot.opacity=0.;
    assert_eq!(original.sublayers,vec![1,2]); assert_eq!(original.animations.len(),1);
    assert_eq!(original.opacity,0.37);
}
#[test] fn absent_pixels_stay_absent() {
    let original=CALayerHostObject::default();
    assert_eq!(original.presentation_snapshot(),original);
}
'''
        exe = ROOT/'.tools/presentation_snapshot_tests.exe'
        old_exe = ROOT/'.tools/presentation_snapshot_old_tests.exe'
        old_rust = rust.replace('fn presentation_snapshot' + method,
                                'fn presentation_snapshot(&self) -> Self { self.clone() }\n')
        self.assertNotEqual(old_rust, rust)
        subprocess.run([str(Path.home() / '.cargo/bin/rustc.exe'),'--test','--edition=2021','-','-o',str(old_exe)],input=old_rust,text=True,check=True)
        old = subprocess.run([str(old_exe)],capture_output=True,text=True)
        self.assertNotEqual(old.returncode,0,'Old deep clone must fail the zero-copy assertion')
        self.assertIn('p.0.is_empty()',old.stdout + old.stderr)
        subprocess.run([str(Path.home() / '.cargo/bin/rustc.exe'),'--test','--edition=2021','-','-o',str(exe)],input=rust,text=True,check=True)
        subprocess.run([str(exe)],check=True)

    def test_only_snapshot_presence_is_consumed(self):
        animation=(ROOT/'src/frameworks/core_animation/animation.rs').read_text(encoding='utf-8')
        self.assertIn('original.presentation_snapshot()',animation)
        composition=(ROOT/'src/frameworks/core_animation/composition.rs').read_text(encoding='utf-8')
        self.assertIn('host_obj.presented_pixels.is_some()',composition)
        self.assertIn('= original_host_obj.presented_pixels',composition)

if __name__=='__main__': unittest.main()
