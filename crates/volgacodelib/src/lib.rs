#![allow(clippy::missing_safety_doc)]
#![warn(missing_docs)]
//! VolgaCodeLib - библиотека созданная штрих-кодов
//!
//! ### Инструкция по подключению к [Oracle Forms][oracle]
//! ### Инструкция по подключению к [C][c]

use std::{
    ffi::{CStr, CString, c_char, c_uchar, c_uint},
    ptr,
    str::Utf8Error,
};

#[cfg(doc)]
use volgacode::CodeType;
use volgacode::{CodeConfig, CodeCreator, CodeSize, VolgaCodeError};

/// Результат создания кода
///
/// Возвращается функцией [`generate`]. Чтобы получить поля структуры используются методы:
/// - [`get_len`] - Получить размер ответа
/// - [`write_to_buf`] - Записать данные в буфер
/// - [`get_error`] - Получить текст ошибки (если она есть)
/// - [`free`] - Освободить память выделенную для [Code]
///
/// <div class="warning">
///
/// ### Важно!
/// После использования [`Code`] нужно чистить память используя [`free(code)`][free]
///
/// </div>
#[repr(C)]
#[derive(Debug)]
pub struct Code {
    len: u32,
    data_ptr: *mut c_uchar,
    err: *mut c_char,
}

#[unsafe(no_mangle)]
/// Генерирует PNG изображение штрих-кода
///
/// Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
///
/// ## Параметры
/// - `data` - Указатель на строку с данными
/// - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType]
/// - `size` - Размер кода в пикселях
pub extern "C" fn generate(
    data: *const c_char,
    code_type: *const c_char,
    size: c_uint,
) -> *mut Code {
    let code = _generate_code(data, code_type, size).unwrap_or_else(Code::from);

    Box::into_raw(Box::new(code))
}

#[unsafe(no_mangle)]
/// Получить размер ответа
///
/// ## Параметры
/// - `code` - Указатель на [Code]
pub unsafe extern "C" fn get_len(code: *const Code) -> u32 {
    if code.is_null() {
        return 0;
    }

    unsafe { (*code).len }
}

#[unsafe(no_mangle)]
/// Записать данные в буфер
///
/// ## Параметры
/// - `code` - Указатель на [Code]
/// - `buf` - Указатель на выходной буфер
///
/// Размер `buf` должен быть не меньше чем длина из функции [`get_len`]
pub unsafe extern "C" fn write_to_buf(code: *const Code, buf: *mut c_uchar) {
    if code.is_null() {
        return;
    }

    unsafe {
        let code = &*code;
        ptr::copy_nonoverlapping(code.data_ptr, buf, code.len as usize);
    }
}

#[unsafe(no_mangle)]
/// Получить текст ошибки (если она есть)
///
/// ## Параметры
/// - `code` - Указатель на [Code]
/// - `string` - Указатель на выходную строку
pub unsafe extern "C" fn get_error(code: *const Code, string: *mut c_char) {
    if code.is_null() {
        return;
    }

    unsafe {
        let err = CStr::from_ptr((*code).err);

        if !err.is_empty() {
            ptr::copy_nonoverlapping(err.as_ptr(), string, err.count_bytes() + 1);
        }
    };
}

#[unsafe(no_mangle)]
/// Освободить память выделенную для [Code]
///
/// ## Параметры
/// - `code` - Указатель на [Code]
pub unsafe extern "C" fn free(code: *mut Code) {
    unsafe {
        if !code.is_null() {
            drop(Box::from_raw(code));
        }
    }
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

impl From<CodeGenerationError> for Code {
    fn from(err: CodeGenerationError) -> Self {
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

fn _generate_code(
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
        .generate_bytes()
        .map(Code::new)
        .map_err(CodeGenerationError::from)
}

enum CodeGenerationError {
    NoDataError,
    VolgaCode(VolgaCodeError),
    Utf8Error(Utf8Error),
}

impl CodeGenerationError {
    pub fn text(&self) -> String {
        match self {
            CodeGenerationError::NoDataError => "No data provided".to_string(),
            CodeGenerationError::Utf8Error(err) => format!("Utf-8 err: {err}"),
            CodeGenerationError::VolgaCode(volga_code_error) => format!("{volga_code_error}"),
        }
    }
}

impl From<Utf8Error> for CodeGenerationError {
    fn from(value: Utf8Error) -> Self {
        Self::Utf8Error(value)
    }
}

impl From<VolgaCodeError> for CodeGenerationError {
    fn from(value: VolgaCodeError) -> Self {
        Self::VolgaCode(value)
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

        let code = generate(data.as_ptr() as *const i8, c"ITF".as_ptr(), 20);

        let data_from_code = unsafe { image_from_ptr((*code).data_ptr, (*code).len as usize) };

        assert_eq!(correct_data, data_from_code);

        unsafe {
            free(code);
        }
    }

    #[test]
    fn null_pointers() {
        let code = generate(ptr::null(), ptr::null(), 20);

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert_eq!(error, "No data provided");

        unsafe {
            free(code);
        }
    }

    #[test]
    fn incorrect_code() {
        let data = c"03\x99\t345";

        let code = generate(data.as_ptr(), c"ITF".as_ptr(), 20);

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert!(error.contains("Utf-8 err:"));

        unsafe {
            free(code);
        }
    }

    #[test]
    fn incorrect_code_type() {
        let data = c"034345";

        let code = generate(data.as_ptr(), c"ITF_F".as_ptr(), 20);

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert_eq!(error, "Unknown code type: ITF_F");

        unsafe {
            free(code);
        }
    }

    #[test]
    fn correct_get_len() {
        let data = "123456\0";
        let correct_data = get_correct_bytes(data);

        let code = generate(data.as_ptr() as *const i8, c"ITF".as_ptr(), 20);

        unsafe {
            assert_eq!(correct_data.len(), get_len(code) as usize);
            free(code);
        }
    }

    #[test]
    fn correct_write_to_buf() {
        let data = "123456\0";
        let correct_data = get_correct_bytes(data);

        let code = generate(data.as_ptr() as *const i8, c"ITF".as_ptr(), 20);

        unsafe {
            let len = get_len(code) as usize;
            let buf = alloc::alloc(Layout::array::<u8>(len).unwrap());

            write_to_buf(code, buf);

            assert_eq!(
                correct_data,
                Vec::from_raw_parts(buf, len, len).into_boxed_slice()
            );

            free(code);
        }
    }

    #[test]
    fn correct_get_error() {
        let data = c"03\x99\t345";

        let code = generate(data.as_ptr(), c"ITF".as_ptr(), 20);

        unsafe {
            let str_layout = Layout::array::<u8>(3000).unwrap();
            let buf = alloc::alloc(str_layout);

            get_error(code, buf as *mut i8);

            let error = CStr::from_ptr(buf as *const i8).to_str().unwrap();

            assert!(error.contains("Utf-8 err:"));

            alloc::dealloc(buf, str_layout);
            free(code);
        }
    }

    unsafe fn image_from_ptr(vec_ptr: *const u8, len: usize) -> Box<[u8]> {
        unsafe {
            let data = alloc::alloc(Layout::array::<u8>(len).unwrap());
            ptr::copy(vec_ptr, data, len);

            Vec::from_raw_parts(data, len, len).into_boxed_slice()
        }
    }

    fn get_correct_bytes(data: &str) -> Box<[u8]> {
        CodeCreator::new(
            data,
            &CodeConfig {
                code_type: CodeType::Itf,
                size: CodeSize::from(20),
            },
        )
        .generate_bytes()
        .unwrap()
    }
}

// #[cfg(doc)]
pub mod oracle {
    //! # Инструкция: Подключение библиотеки в Oracle Forms
    //!
    //! ### В триггере `WHEN-NEW-FORM-INSTANCE` нужно написать следующий код:
    //! ```sql
    #![doc = include_str!("../examples/declare.sql")]
    //! ```
    //!
    //! ### Затем можно использовать в форме:
    //!
    //! ```sql
    #![doc = include_str!("../examples/usage.sql")]
    //! ```
}

// #[cfg(doc)]
pub mod c {
    //! # Инструкция: Подключение к Си
    //!
    //! ### Подключить заголовочный файл [volgacodelib.h](../volgacodelib.h)
    //! ```c
    #![doc = include_str!("../volgacodelib.h")]
}
