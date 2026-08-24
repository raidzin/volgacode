use std::{
    ffi::{CStr, CString, c_char, c_uchar, c_uint},
    io::Cursor,
    ptr,
};

use image::{ImageFormat, RgbaImage};
use volgacode::CodeConfig;

#[repr(C)]
#[derive(Debug)]
pub struct Code {
    len: u32,
    data_ptr: *mut c_uchar,
    err: *mut c_char,
}

impl Code {
    fn new(data: Vec<u8>) -> Self {
        let (data_ptr, len, _) = data.into_raw_parts();
        Code {
            data_ptr,
            len: len as u32,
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

impl Drop for Code {
    fn drop(&mut self) {
        unsafe {
            if !self.data_ptr.is_null() {
                drop(Vec::from_raw_parts(
                    self.data_ptr,
                    self.len as usize,
                    self.len as usize,
                ));
            }
            if !self.err.is_null() {
                drop(CString::from_raw(self.err));
            }
        }
    }
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn generate_code(
    data: *const c_char,
    code_type: *const c_char,
    size: c_uint,
) -> *mut Code {
    let code = match get_code(data, code_type, size) {
        Ok(code) => code,
        Err(code) => code,
    };

    Box::into_raw(Box::new(code))
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn free_code(code: *mut Code) {
    unsafe {
        drop(Box::from_raw(code));
    }
}

fn get_code(data: *const c_char, code_type: *const c_char, size: c_uint) -> Result<Code, Code> {
    if data.is_null() {
        return Err(Code::err("Set empty data"));
    }
    let data = decode_raw_str(data)?;

    let code_type = decode_raw_str(code_type)?;
    let code_type = code_type
        .as_str()
        .try_into()
        .map_err(|err| Code::err(&format!("Code type err: {err}")))?;

    let mut config = CodeConfig {
        code_type,
        ..Default::default()
    };

    if size != 0 {
        config.size = size;
    }

    volgacode::create_barcode(&data, config)
        .map(Code::from)
        .map_err(|err| Code::err(&format!("Encode err: {err}")))
}

fn image_to_png(image: RgbaImage) -> Result<Vec<u8>, Code> {
    let mut image_buffer = Cursor::new(Vec::new());

    image
        .write_to(&mut image_buffer, ImageFormat::Png)
        .map(|_| image_buffer.into_inner())
        .map_err(|_| Code::err("Image buffer error"))
}

fn decode_raw_str(raw_str: *const c_char) -> Result<String, Code> {
    unsafe {
        CStr::from_ptr(raw_str)
            .to_str()
            .map(|str| str.to_string())
            .map_err(|err| Code::err(&format!("Decode err: {err}")))
    }
}

fn encode_str_to_raw(string: &str) -> *mut c_char {
    match CString::new(string) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn raw_response_structure() {
        let code = generate_code(
            "123456".as_ptr() as *const i8,
            "ITF".as_ptr() as *const i8,
            20,
        );

        let data = code.addr() as *const i8;

        let mut len = vec![0i8; 20];

        unsafe {
            data.copy_to(len.as_mut_ptr(), 20);
        }

        assert_eq!(len, vec![]);
    }
}
