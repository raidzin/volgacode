#![allow(clippy::missing_safety_doc)]
#![warn(missing_docs)]
//! VolgaCodeLib - библиотека созданная штрих-кодов
//!
//! Инструкция по подключению к [**Oracle Forms**][oracle]

mod code;
mod error;

pub use code::Code;
use error::CodeGenerationError;
use std::{
    ffi::{CStr, c_char, c_uchar, c_uint},
    ptr,
};

use volgacode::{CodeConfig, CodeCreator, CodeSize};

/// Генерирует PNG изображение штрих-кода - [Code]
///
/// Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
///
/// ## Параметры
/// - `data` - Указатель на строку с данными
/// - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType][volgacode::CodeType]
/// - `size` - Размер кода в пикселях
///
/// # Примеры
///
/// ```rust
/// use volgacodelib::generate;
///
/// let code = generate(c"123456".as_ptr(), c"itf".as_ptr(), 0);
/// ```
#[unsafe(no_mangle)]
pub extern "C" fn generate(
    data: *const c_char,
    code_type: *const c_char,
    size: c_uint,
) -> *mut Code {
    let code = _generate_code(data, code_type, size).unwrap_or_else(Code::from);

    Box::into_raw(Box::new(code))
}

/// Получить количество байтов в изображении
///
/// ## Параметры
/// - `code` - Указатель на [Code]
///
/// # Примеры
///
/// ```rust
/// # use std::ptr;
/// # use std::ffi::c_char;
/// # use volgacodelib::{Code, get_len, generate};
///
/// let code = generate(c"123456".as_ptr(), c"itf".as_ptr(), 0);
///
/// unsafe {
///     assert_eq!(get_len(code as *const Code), 345);
///     assert_eq!(get_len(ptr::null()), 0);
/// }
///
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_len(code: *const Code) -> u32 {
    if code.is_null() {
        return 0;
    }

    unsafe { (*code).len }
}

/// Записать данные` в буфер
///
/// ## Параметры
/// - `code` - Указатель на [Code]
/// - `buf` - Указатель на выходной буфер
///
/// Размер `buf` должен быть не меньше чем длина из функции [`get_len`]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_to_buf(code: *const Code, buf: *mut c_uchar) {
    if code.is_null() {
        return;
    }

    unsafe {
        let code = &*code;
        ptr::copy_nonoverlapping(code.data_ptr, buf, code.len as usize);
    }
}

/// Получить текст ошибки (если она есть)
///
/// ## Параметры
/// - `code` - Указатель на [Code]
/// - `string` - Указатель на выходную строку
#[unsafe(no_mangle)]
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

/// Освободить память выделенную для [Code]
///
/// ## Параметры
/// - `code` - Указатель на [Code]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(code: *mut Code) {
    unsafe {
        if !code.is_null() {
            drop(Box::from_raw(code));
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

#[cfg(doc)]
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
