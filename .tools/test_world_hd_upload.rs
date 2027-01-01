//! Standalone harness for real world_hd.rs invalidation/dedup logic.
//! SHA1/PNG loading are stubs: this tests tracked uploads, not fingerprint decoding.
#![allow(dead_code, non_snake_case)]
extern crate self as sha1;
pub trait Digest { fn digest(_: &[u8]) -> Self; }
pub struct Sha1;
impl Digest for Sha1 { fn digest(_: &[u8]) -> Self { Self } }
impl std::fmt::LowerHex for Sha1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "dbee58d81d0e0af954f0e24578b0321d09862de8") }
}
macro_rules! log_no_panic { ($($args:tt)*) => { let _ = format_args!($($args)*); }; }
mod gles {
    pub mod gles11_raw {
        pub const RGB:u32=0x1907; pub const RGBA:u32=0x1908;
        pub const UNSIGNED_BYTE:u32=0x1401; pub const UNSIGNED_SHORT_4_4_4_4:u32=0x8033;
        pub const TEXTURE_2D:u32=0xde1; pub const TEXTURE_BINDING_2D:u32=0x8069;
        pub const MAX_TEXTURE_SIZE:u32=0xd33;
    }
    pub trait GLES {
        unsafe fn GetIntegerv(&mut self, p:u32, v:*mut i32);
        unsafe fn BindTexture(&mut self, t:u32, v:u32);
        unsafe fn TexImage2D(&mut self,t:u32,l:i32,i:i32,w:i32,h:i32,b:i32,f:u32,k:u32,p:*const std::ffi::c_void);
    }
}
mod paths {
    pub struct ResourceFile;
    impl ResourceFile {
        pub fn open(_: &str)->Result<Self,String> { Ok(Self) }
        pub fn get(self)->std::io::Cursor<Vec<u8>> {
            let mut header = b"\x89PNG\r\n\x1a\n\0\0\0\0IHDR".to_vec();
            header.extend(2048u32.to_be_bytes()); header.extend(1536u32.to_be_bytes());
            std::io::Cursor::new(header)
        }
    }
}
mod image {
    pub struct Image(Vec<u8>);
    impl Image {
        pub fn straight_rgba(_: &[u8])->Result<((u32,u32),Vec<u8>),String> { unreachable!() }
        pub fn from_bytes(_: &[u8])->Result<Self,String> { Ok(Self(vec![255;2048*1536*4])) }
        pub fn dimensions(&self)->(u32,u32) { (2048,1536) }
        pub fn pixels(&self)->&[u8] { &self.0 }
    }
}
#[path="../src/world_hd_cache.rs"] mod world_hd_cache;
#[path="../src/world_hd_layout.rs"] mod world_hd_layout;
#[path="../src/world_hd.rs"] mod runtime;

#[test]
fn tracked_upload_invalidation() {
    use gles::gles11_raw as gl;
    struct Fake { calls: usize }
    impl gles::GLES for Fake {
        unsafe fn GetIntegerv(&mut self,p:u32,v:*mut i32) { *v=if p==gl::MAX_TEXTURE_SIZE {4096} else {9}; }
        unsafe fn BindTexture(&mut self,_:u32,_:u32) {}
        unsafe fn TexImage2D(&mut self,_:u32,_:i32,_:i32,_:i32,_:i32,_:i32,_:u32,_:u32,_:*const std::ffi::c_void) { self.calls+=1; }
    }
    let mut state=runtime::State::default();
    let mut gpu=Fake{calls:0};
    let mut bytes=vec![0;1024*1024*3];
    let upload=|s:&mut runtime::State,g:&mut Fake,b:&[u8]| unsafe {
        s.upload(g,gl::TEXTURE_2D,0,gl::RGB as i32,1024,1024,0,gl::RGB,gl::UNSIGNED_BYTE,b.as_ptr().cast(),(true,false,false))
    };
    assert!(upload(&mut state,&mut gpu,&bytes)); assert_eq!(gpu.calls,1);
    assert!(upload(&mut state,&mut gpu,&bytes)); assert_eq!(gpu.calls,1);
    bytes[0]=1;
    assert!(upload(&mut state,&mut gpu,&bytes)); assert_eq!(gpu.calls,2);
    unsafe { state.restore_bound(&mut gpu,gl::TEXTURE_2D); }
    assert_eq!(gpu.calls,3);
    assert!(!upload(&mut state,&mut gpu,&bytes));
    state.delete(&[9]);
    assert!(upload(&mut state,&mut gpu,&bytes)); assert_eq!(gpu.calls,4);
}
