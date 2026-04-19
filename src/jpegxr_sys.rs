#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(non_upper_case_globals)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(target_arch = "wasm32")]
unsafe extern "C" {
    pub fn PixelFormatLookup(pPI: *mut PKPixelInfo, uLookupType: U8) -> ERR;
    pub fn PKImageDecode_Create_WMP(ppID: *mut *mut PKImageDecode) -> ERR;
}
