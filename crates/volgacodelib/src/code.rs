use std::{
    ffi::{c_char, c_uchar, c_uint, CStr, CString},
    ptr,
};

use image::ImageFormat;
use volgacode::{CodeConfig, CodeCreator, CodeSize};

use crate::error::CodeGenerationError;

/// Результат создания кода
///
/// Возвращается функцией [`generate`][crate::generate]. Чтобы получить поля структуры используются методы:
/// - [`get_len`][crate::get_len] - Получить размер ответа
/// - [`write_to_buf`][crate::write_to_buf] - Записать данные в буфер
/// - [`get_error`][crate::get_error] - Получить текст ошибки (если она есть)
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
    pub(super) len: u32,
    pub(super) data_ptr: *mut c_uchar,
    pub(super) err: *mut c_char,
}

impl Code {
    pub(super) unsafe fn generate(
        data: *const c_char,
        code_type: *const c_char,
        size: c_uint,
    ) -> Result<Code, CodeGenerationError> {
        if data.is_null() {
            return Err(CodeGenerationError::NoDataError);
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
        Code {
            data_ptr: ptr::null_mut(),
            len: 0,
            err: err_text_to_raw(err.text()),
        }
    }

    fn new(data: Box<[u8]>) -> Self {
        Code {
            len: data.len() as u32,
            data_ptr: Box::into_raw(data) as *mut u8,
            err: ptr::null_mut(),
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

fn err_text_to_raw(string: String) -> *mut c_char {
    CString::new(string)
        .expect("Found `\\0` byte in err text")
        .into_raw()
}
