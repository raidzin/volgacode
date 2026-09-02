use std::{
    ffi::{CString, c_char, c_uchar},
    ptr,
};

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
    pub(crate) len: u32,
    pub(crate) data_ptr: *mut c_uchar,
    pub(crate) err: *mut c_char,
}

impl Code {
    pub(crate) fn new(data: Box<[u8]>) -> Self {
        Code {
            len: data.len() as u32,
            data_ptr: Box::into_raw(data) as *mut u8,
            err: ptr::null_mut(),
        }
    }
}

impl From<CodeGenerationError> for Code {
    fn from(err: CodeGenerationError) -> Self {
        Code {
            data_ptr: ptr::null_mut(),
            len: 0,
            err: err_text_to_raw(err.text()),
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

fn err_text_to_raw(string: String) -> *mut c_char {
    CString::new(string)
        .expect("Found `\\0` byte in err text")
        .into_raw()
}
