//! VolgaCodeLib - библиотека созданная штрих-кодов
//!
//! [Инструкция по подключению к **Oracle Forms**][oracle]
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod code;

use std::{
    ffi::{CStr, c_char, c_uchar, c_void},
    ptr,
};

pub use code::Code;

/// Генерирует JPEG изображение штрих-кода - [Code]
///
/// Все строки должны быть **utf-8** и заканчиваться нуль байтом `\0`
///
/// # Параметры
/// - `data` - Указатель на строку с данными
/// - `code_type` - Указатель на строку с типом кода. Варианты есть в [CodeType][volgacode::CodeType]
/// - `size` - Размер кода в пикселях
///
/// # Примеры
///
/// ```rust
/// # use volgacodelib::{free, generate};
///
/// let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
///
/// unsafe { free(code) }
/// ```
/// # Safety
///
/// Данные и тип кода обязательно должны кончаться '\0' байтом
#[unsafe(no_mangle)]
pub unsafe extern "C" fn generate(
    data: *const c_char,
    code_type: *const c_char,
    size: u32,
) -> *const Code {
    unsafe {
        Code::generate(data, code_type, size)
            .unwrap_or_else(Code::err)
            .into_raw()
    }
}

/// Получить количество байтов в изображении
///
/// # Параметры
/// - `code` - Указатель на [Code]
///
/// # Примеры
///
/// ```rust
/// # use std::ptr;
/// # use volgacodelib::{Code, free, generate, get_len};
///
/// let code = unsafe { generate(c"123456".as_ptr(), c"itf".as_ptr(), 0) };
///
/// unsafe {
///     assert_eq!(get_len(code as *const Code), 1517);
///     assert_eq!(get_len(ptr::null()), 0);
/// }
///
/// # unsafe { free(code) }
/// ```
/// # Safety
///
/// Указатель обязан быть на структуру [Code]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_len(code: *const Code) -> u32 {
    if code.is_null() {
        return 0;
    }

    unsafe { (*code).data_len }
}

/// Записать данные` в буфер
///
/// # Параметры
/// - `code` - Указатель на [Code]
/// - `buf` - Указатель на выходной буфер
///
/// # Safety
///
/// - Указатель обязан быть на структуру [Code]
/// - Размер `buf` должен быть не меньше чем длина из функции [`get_len`]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_to_buf(code: *const Code, buf: *mut c_uchar) {
    if code.is_null() {
        return;
    }

    unsafe {
        let code = &*code;
        ptr::copy_nonoverlapping(code.data, buf, code.data_len as usize);
    }
}

/// Получить количество байтов в ошибке
///
/// # Параметры
/// - `code` - Указатель на [Code]
///
/// # Safety
/// Указатель обязан быть на структуру [Code]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_err_len(code: *const Code) -> u32 {
    if code.is_null() {
        return 0;
    }

    unsafe { (*code).err_len }
}

/// Получить текст ошибки (если она есть)
///
/// # Параметры
/// - `code` - Указатель на [Code]
/// - `string` - Указатель на выходную строку
///
/// # Safety
///
/// - Указатель обязан быть на структуру [Code]
/// - Размер `str_buf` должен быть не меньше чем длина из функции [`get_err_len`]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn write_err_to_buf(code: *const Code, str_buf: *mut c_char) {
    if code.is_null() {
        return;
    }

    unsafe {
        let code = &*code;

        if code.err_len == 0 {
            return;
        }

        let err = CStr::from_ptr(code.err);
        ptr::copy_nonoverlapping(err.as_ptr(), str_buf, err.count_bytes() + 1);
    }
}

/// Освободить память выделенную для [Code]
///
/// # Параметры
/// - `code` - Указатель на [Code]
///
/// # Safety
/// Указатель обязан быть на структуру [Code]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn free(code: *mut c_void) {
    unsafe {
        if !code.is_null() {
            drop(Code::from_raw(code as *mut Code));
        }
    }
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use std::alloc::{self, Layout};

    use image::ImageFormat;
    use volgacode::{CodeConfig, CodeGenerator, CodeType};

    use super::*;

    #[test]
    fn correct_data() {
        const DATA: &str = "123456\0";
        const SIZE: u32 = 20;
        let correct_data = get_correct_bytes(DATA, Some(SIZE));

        let code = unsafe { generate(DATA.as_ptr() as *const i8, c"ITF".as_ptr(), SIZE) };

        let data_from_code = unsafe { image_from_ptr((*code).data, (*code).data_len as usize) };

        assert_eq!(correct_data, data_from_code);

        unsafe {
            free(code as *mut c_void);
        }
    }

    #[test]
    fn default_size() {
        const DATA: &str = "123456\0";
        const SIZE: u32 = 0; // it shout be default
        let correct_data = get_correct_bytes(DATA, None);

        let code = unsafe { generate(DATA.as_ptr() as *const i8, c"ITF".as_ptr(), SIZE) };

        let data_from_code = unsafe { image_from_ptr((*code).data, (*code).data_len as usize) };

        assert_eq!(correct_data, data_from_code);

        unsafe {
            free(code as *mut c_void);
        }
    }

    #[test]
    fn null_pointers() {
        let code = unsafe { generate(ptr::null(), ptr::null(), 20) };

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert_eq!(error, "No data provided");

        unsafe {
            free(code as *mut c_void);
        }
    }

    #[test]
    fn incorrect_code() {
        const DATA: &CStr = c"03\x99\t345";

        let code = unsafe { generate(DATA.as_ptr(), c"ITF".as_ptr(), 20) };

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert!(error.contains("Utf-8 err:"));

        unsafe {
            free(code as *mut c_void);
        }
    }

    #[test]
    fn incorrect_code_type() {
        const DATA: &CStr = c"034345";

        let code = unsafe { generate(DATA.as_ptr(), c"ITF_F".as_ptr(), 20) };

        let error = unsafe { CStr::from_ptr((*code).err).to_str().unwrap() };

        assert_eq!(error, "Unknown code type: ITF_F");

        unsafe {
            free(code as *mut c_void);
        }
    }

    #[test]
    fn correct_get_len() {
        const DATA: &str = "123456\0";
        const SIZE: u32 = 20;
        let correct_data = get_correct_bytes(DATA, Some(SIZE));

        let code = unsafe { generate(DATA.as_ptr() as *const i8, c"ITF".as_ptr(), SIZE) };

        unsafe {
            assert_eq!(correct_data.len(), get_len(code) as usize);
            free(code as *mut c_void);
        }
    }

    #[test]
    fn correct_write_to_buf() {
        const DATA: &str = "123456\0";
        const SIZE: u32 = 20;
        let correct_data = get_correct_bytes(DATA, Some(SIZE));

        let code = unsafe { generate(DATA.as_ptr() as *const i8, c"ITF".as_ptr(), SIZE) };

        unsafe {
            let len = get_len(code) as usize;
            let buf = alloc::alloc(Layout::array::<u8>(len).unwrap());

            write_to_buf(code, buf);

            assert_eq!(
                correct_data,
                Vec::from_raw_parts(buf, len, len).into_boxed_slice()
            );

            free(code as *mut c_void);
        }
    }

    #[test]
    fn correct_get_error() {
        const DATA: &CStr = c"03\x99\t345";
        const SIZE: u32 = 20;

        let code = unsafe { generate(DATA.as_ptr(), c"ITF".as_ptr(), SIZE) };

        unsafe {
            let str_layout = Layout::array::<u8>(3000).unwrap();
            let buf = alloc::alloc(str_layout);

            write_err_to_buf(code, buf as *mut i8);

            let error = CStr::from_ptr(buf as *const i8).to_str().unwrap();

            assert!(error.contains("Utf-8 err:"));

            alloc::dealloc(buf, str_layout);
            free(code as *mut c_void);
        }
    }

    unsafe fn image_from_ptr(vec_ptr: *const u8, len: usize) -> Box<[u8]> {
        unsafe {
            let data = alloc::alloc(Layout::array::<u8>(len).unwrap());
            ptr::copy(vec_ptr, data, len);

            Vec::from_raw_parts(data, len, len).into_boxed_slice()
        }
    }

    fn get_correct_bytes(data: &str, size: Option<u32>) -> Box<[u8]> {
        CodeGenerator::new(data, &CodeConfig::new_for(CodeType::Itf).with_size(size))
            .generate_bytes(ImageFormat::Jpeg)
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
    //! ```sql
    #![doc = include_str!("../examples/usage.sql")]
    //! ```
}
