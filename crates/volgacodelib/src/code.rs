use std::{
    ffi::{CStr, CString, c_char, c_uchar, c_uint},
    ptr,
};

use image::ImageFormat;
use volgacode::{CodeConfig, CodeCreator, CodeSize};

use crate::error::CodeGenerationError;

/// Результат создания кода
///
/// Возвращается функцией [`generate`][crate::generate]. Чтобы получить поля структуры используются методы:
/// - [`get_len`][crate::get_len] - Получить длину ответа
/// - [`write_to_buf`][crate::write_to_buf] - Записать данные в буфер
/// - [`get_err_len`][crate::get_err_len] - Получить длину ошибки
/// - [`write_err_to_buf`][crate::write_err_to_buf] - Получить текст ошибки (если она есть)
/// - [`free`][crate::free] - Освободить память выделенную для [Code]
///
/// <div class="warning">
///
/// ### Важно!
/// После использования [`Code`] нужно чистить память используя [`free(code)`][crate::free]
///
/// </div>
#[repr(C)]
#[derive(Debug)]
pub struct Code {
    pub(super) data_len: u16,
    pub(super) err_len: u16,
    pub(super) data: *const c_uchar,
    pub(super) err: *const c_char,
}

impl Code {
    pub(super) unsafe fn generate(
        data: *const c_char,
        code_type: *const c_char,
        size: c_uint,
    ) -> Result<Code, CodeGenerationError> {
        if data.is_null() {
            return Err(CodeGenerationError::NoData);
        }
        if code_type.is_null() {
            return Err(CodeGenerationError::NoCodeType);
        }

        let data = unsafe { CStr::from_ptr(data).to_str()? };

        let code_type = unsafe { CStr::from_ptr(code_type).to_str()?.try_into()? };

        let config = CodeConfig {
            code_type,
            size: CodeSize::from(size),
        };

        CodeCreator::new(data, &config)
            .generate_bytes(ImageFormat::Jpeg)
            .map(Code::new)
            .map_err(CodeGenerationError::from)
    }

    pub(super) fn err(err: CodeGenerationError) -> Self {
        let err_text = err.text();
        Code {
            data_len: 0,
            err_len: err_text.len() as u16,
            data: ptr::null(),
            err: err_text_to_raw(err_text),
        }
    }

    fn new(data: Box<[u8]>) -> Self {
        Code {
            data_len: data.len() as u16,
            err_len: 0,
            data: Box::into_raw(data) as *mut u8,
            err: ptr::null(),
        }
    }

    #[must_use = "You should use this ref for cleanup"]
    pub(super) fn into_raw(self) -> *mut Self {
        Box::into_raw(Box::new(self))
    }

    pub(super) unsafe fn from_raw(code: *mut Self) -> Self {
        unsafe { *Box::from_raw(code) }
    }
}

impl Drop for Code {
    fn drop(&mut self) {
        unsafe {
            if !self.data.is_null() {
                drop(Vec::from_raw_parts(
                    self.data as *mut u8,
                    self.data_len as usize,
                    self.data_len as usize,
                ));
            }
            if !self.err.is_null() {
                drop(CString::from_raw(self.err as *mut c_char));
            }
        }
    }
}

fn err_text_to_raw(string: String) -> *mut c_char {
    CString::new(string)
        .expect("Found `\\0` byte in err text")
        .into_raw()
}

#[cfg(test)]
mod test {
    use std::ptr;

    use super::*;

    #[test]
    fn creation_without_code_type() {
        let code = unsafe { Code::generate(c"1234".as_ptr(), ptr::null(), 0) };

        assert!(code.is_err());
    }
}
