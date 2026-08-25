use std::{
    ffi::{CStr, CString, c_char, c_uchar, c_uint},
    ptr,
    str::Utf8Error,
};

use volgacode::{CodeConfig, TryIntoCodeTypeError, VolgaCodeError};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn generate_code(
    data: *const c_char,
    code_type: *const c_char,
    size: c_uint,
) -> *mut Code {
    let code = _generate_code(data, code_type, size).unwrap_or_else(Code::from);

    Box::into_raw(Box::new(code))
}

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn free_code(code: *mut Code) {
    unsafe {
        if !code.is_null() {
            drop(Box::from_raw(code));
        }
    }
}

fn _generate_code<'a>(
    data: *const c_char,
    code_type: *const c_char,
    size: c_uint,
) -> Result<Code, CodeGenerationError<'a>> {
    if data.is_null() {
        return Err(CodeGenerationError::NoDataError);
    }

    let data = unsafe { CStr::from_ptr(data).to_str()? };

    let code_type = unsafe { CStr::from_ptr(code_type).to_str()?.try_into()? };

    let mut config = CodeConfig {
        code_type,
        ..Default::default()
    };

    if size != 0 {
        config.size = size;
    }

    volgacode::convert_to_image(volgacode::create_barcode(&data, config)?)
        .map(Code::new)
        .map_err(CodeGenerationError::from)
}

#[repr(C)]
#[derive(Debug)]
pub struct Code {
    len: u32,
    data_ptr: *mut c_uchar,
    err: *mut c_char,
}

impl Code {
    fn new(data: Box<[u8]>) -> Self {
        Code {
            len: data.len() as u32,
            data_ptr: Box::into_raw(data) as *mut u8,
            err: ptr::null_mut(),
        }
    }
}

impl<'a> From<CodeGenerationError<'a>> for Code {
    fn from(err: CodeGenerationError<'a>) -> Self {
        Code {
            data_ptr: ptr::null_mut(),
            len: 0,
            err: encode_str_to_raw(err.text()),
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

pub enum CodeGenerationError<'a> {
    NoDataError,
    UnknownCodeType(&'a str),
    Generation(String),
    ConvertToPng,
    Utf8Error(Utf8Error),
}

impl<'a> CodeGenerationError<'a> {
    pub fn text(&self) -> String {
        match self {
            CodeGenerationError::NoDataError => "No data provided".to_string(),
            CodeGenerationError::UnknownCodeType(code_type) => {
                format!("Unknown code_type: {code_type}")
            }
            CodeGenerationError::Generation(err) => format!("Generation err: {err}"),
            CodeGenerationError::ConvertToPng => "Cant convert to png".to_string(),
            CodeGenerationError::Utf8Error(err) => format!("Utf-8 err: {err}"),
        }
    }
}

impl<'a> From<Utf8Error> for CodeGenerationError<'a> {
    fn from(value: Utf8Error) -> Self {
        Self::Utf8Error(value)
    }
}

impl<'a> From<TryIntoCodeTypeError<'a>> for CodeGenerationError<'a> {
    fn from(value: TryIntoCodeTypeError<'a>) -> Self {
        match value {
            TryIntoCodeTypeError::UnknownCodeType(code_type) => Self::UnknownCodeType(code_type),
        }
    }
}

impl<'a> From<VolgaCodeError> for CodeGenerationError<'a> {
    fn from(value: VolgaCodeError) -> Self {
        match value {
            VolgaCodeError::Generator(err) => CodeGenerationError::Generation(format!("{err}")),
            VolgaCodeError::ConvertToPng => CodeGenerationError::ConvertToPng,
        }
    }
}

fn encode_str_to_raw(string: String) -> *mut c_char {
    match CString::new(string) {
        Ok(c_string) => c_string.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(test)]
mod test {
    use std::alloc::{self, Layout};

    use volgacode::CodeType;

    use super::*;

    #[test]
    fn correct_data() {
        let data = "123456\0";
        let correct_data = get_correct_bytes(data);

        let code = generate_code(
            data.as_ptr() as *const i8,
            "ITF\0".as_ptr() as *const i8,
            20,
        );

        let data_from_code = unsafe { image_from_ptr((*code).data_ptr, (*code).len as usize) };

        assert_eq!(correct_data, data_from_code);

        free_code(code);
    }

    #[test]
    fn null_pointers() {
        let code = generate_code(ptr::null(), ptr::null(), 20);

        free_code(code);
    }

    unsafe fn image_from_ptr(vec_ptr: *const u8, len: usize) -> Box<[u8]> {
        unsafe {
            let data = alloc::alloc(Layout::array::<u8>(len).unwrap());
            ptr::copy(vec_ptr, data, len);

            Vec::from_raw_parts(data, len, len).into_boxed_slice()
        }
    }

    fn get_correct_bytes(data: &str) -> Box<[u8]> {
        volgacode::create_barcode(
            &data,
            CodeConfig {
                code_type: CodeType::Itf,
                size: 20,
            },
        )
        .map(|image| volgacode::convert_to_image(image))
        .inspect_err(|err| {
            dbg!(err);
        })
        .unwrap()
        .unwrap()
    }
}
