use std::{
    ffi::{CStr, CString, c_char, c_uchar, c_uint},
    io::Cursor,
    ptr,
};

use image::{ImageFormat, RgbaImage};
use volgacode::{CodeConfig, create_barcode};

#[repr(C)]
#[derive(Debug)]
pub struct Code {
    data_ptr: *mut c_uchar,
    len: usize,
    err: *mut c_char,
}

impl Code {
    fn new(data: Vec<u8>) -> Self {
        let (data_ptr, len, _) = data.into_raw_parts();
        Code {
            data_ptr,
            len,
            err: ptr::null_mut(),
        }
    }

    fn err(message: &str) -> Self {
        Code {
            data_ptr: ptr::null_mut(),
            len: 0,
            err: encode_str_to_raw(message),
        }
    }
}

impl From<RgbaImage> for Code {
    fn from(value: RgbaImage) -> Self {
        match image_to_png(value) {
            Ok(code_bytes) => Code::new(code_bytes),
            Err(err_code) => err_code,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn generate_code(
    data: *const c_char,
    code_type: *const c_char,
    size: *const c_uint,
) -> *mut Code {
    let code = match get_code(data, code_type, size) {
        Ok(code) => code,
        Err(code) => code,
    };

    Box::into_raw(Box::new(code))
}

#[unsafe(no_mangle)]
pub extern "C" fn free_code(code: *mut Code) {
    unsafe {
        drop(Box::from_raw(code));
    }
}

pub fn get_code(
    data: *const c_char,
    code_type: *const c_char,
    size: *const c_uint,
) -> Result<Code, Code> {
    if data.is_null() {
        return Err(Code::err("Set empty data"));
    }
    let data = decode_raw_str(data)?;

    let code_type = decode_raw_str(code_type)?;
    let code_type = code_type
        .as_str()
        .try_into()
        .map_err(|err| Code::err(&format!("Code type err: {err}")))?;

    let mut code_config = CodeConfig::new();

    if let Some(size) = decode_raw_u32(size) {
        code_config.set_size(size);
    }

    create_barcode(&data, code_type, code_config)
        .map(|barcode| Code::from(barcode))
        .map_err(|err| Code::err(&format!("Encode err: {err}")))
}

pub fn image_to_png(image: RgbaImage) -> Result<Vec<u8>, Code> {
    let mut image_buffer = Cursor::new(Vec::new());

    image
        .write_to(&mut image_buffer, ImageFormat::Png)
        .map(|_| image_buffer.into_inner())
        .map_err(|_| Code::err("Image buffer error"))
}

pub fn decode_raw_str(raw_str: *const c_char) -> Result<String, Code> {
    unsafe {
        CStr::from_ptr(raw_str)
            .to_str()
            .map(|str| str.to_string())
            .map_err(|err| Code::err(&format!("Decode err: {err}")))
    }
}

pub fn decode_raw_u32(raw_u32: *const c_uint) -> Option<u32> {
    if raw_u32.is_null() {
        return None;
    }
    unsafe { Some(raw_u32.read_unaligned()) }
}

pub fn encode_str_to_raw(string: &str) -> *mut c_char {
    match CString::new(string) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}
