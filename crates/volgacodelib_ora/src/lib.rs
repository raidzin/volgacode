//! Библиотека для генерации штрих-кодов с поддержкой OCIEXTP
//!
//! [Инструкция подключения к Oracle][oracle]
#![deny(clippy::unwrap_used)]
#![warn(missing_docs)]

#[cfg(feature = "ora-alloc")]
mod ora_alloc;

use std::{
    ffi::{CStr, c_char, c_uchar, c_uint, c_void},
    ptr,
    str::Utf8Error,
};

use image::{ImageError, ImageFormat};
#[cfg(not(all(test, feature = "test")))]
use ociextp::{
    OCI_ONE_PIECE, OCIEXTPROC_ERROR, OCIEXTPROC_SUCCESS, OCIExtProcContext, OCILobLocator,
    SQLCS_IMPLICIT, sword,
};
#[cfg(all(test, feature = "test"))]
use ociextp_mock::{
    self as ociextp, OCI_ONE_PIECE, OCIEXTPROC_ERROR, OCIEXTPROC_SUCCESS, OCIExtProcContext,
    OCILobLocator, SQLCS_IMPLICIT, sword,
};
use thiserror::Error;
use volgacode::{CodeConfig, VolgaCodeError};

/// Генерация штрих кода
///
/// # Параметры:
/// - `IN  ora_context`: Контекст ORACLE
/// - `IN  code_data`: Строка с данными для кода
/// - `IN  code_type`: Строка с типом кода. Варианты есть в [CodeType][volgacode::CodeType]
/// - `IN  code_size`: Высота кода в пикселях (ширина выводится автоматически)
/// - `OUT generated_code`: Выходной BLOB для изображения
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn generate_code(
    ora_context: *mut OCIExtProcContext,
    code_data: *const c_char,
    code_type: *const c_char,
    code_size: c_uint,
    generated_code: *mut OCILobLocator,
) -> sword {
    #[cfg(all(not(test), feature = "ora-alloc"))]
    unsafe {
        ora_alloc::init_allocator(ora_context);
    }

    match _generate_code(ora_context, code_data, code_type, code_size, generated_code) {
        Ok(_) => OCIEXTPROC_SUCCESS,
        Err(err) => {
            err.raise_to_ora(ora_context);
            OCIEXTPROC_ERROR
        }
    }
}

fn _generate_code(
    ora_context: *mut OCIExtProcContext,
    code_data: *const c_char,
    code_type: *const c_char,
    code_size: c_uint,
    generated_code: *mut OCILobLocator,
) -> Result<(), GenerationError> {
    if ora_context.is_null() || generated_code.is_null() {
        return Err(GenerationError::IncorrectArguments);
    }

    init_ora_env(ora_context)?;

    let data = unsafe { CStr::from_ptr(code_data).to_str()? };
    let code_type = unsafe { CStr::from_ptr(code_type).to_str()?.try_into()? };

    let config = CodeConfig::new_for(code_type).with_size(Some(code_size));

    volgacode::CodeCreator::new(data, &config)
        .generate_bytes(ImageFormat::Jpeg)
        .map(|image_bytes| write_to_blob(image_bytes, generated_code))?
}

/// Initiate oracle environment for OCI
fn init_ora_env(ora_context: *mut OCIExtProcContext) -> Result<(), GenerationError> {
    unsafe {
        if ociextp::ociepgoe(
            ora_context,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        ) == OCIEXTPROC_SUCCESS
        {
            Ok(())
        } else {
            Err(GenerationError::InitEnv)
        }
    }
}

/// Write binary data to oracle blob by locator
fn write_to_blob(data: Box<[u8]>, blob_locator: *mut OCILobLocator) -> Result<(), GenerationError> {
    let mut len = data.len() as u32;
    let data_ptr = Box::into_raw(data) as *mut c_void;

    let lob_write_result = unsafe {
        if ociextp::OCILobWrite(
            ptr::null_mut(),
            ptr::null_mut(),
            blob_locator,
            &mut len as *mut u32,
            1,
            data_ptr,
            len as c_uint,
            OCI_ONE_PIECE as c_uchar,
            ptr::null_mut(),
            None,
            0,
            SQLCS_IMPLICIT as c_uchar,
        ) == OCIEXTPROC_SUCCESS
        {
            Ok(())
        } else {
            Err(GenerationError::WriteToBlob)
        }
    };

    #[cfg(not(feature = "ora-alloc"))]
    unsafe {
        Vec::from_raw_parts(data_ptr, len as usize, len as usize);
    }

    lob_write_result
}

#[derive(Debug, Error)]
enum GenerationError {
    #[error("Incorrect arguments")]
    IncorrectArguments,
    #[error("Cant init oracle env")]
    InitEnv,
    #[error("Incorrect data: {0}")]
    NonUtf8(#[from] Utf8Error),
    #[error("{0}")]
    VolgaCode(#[from] VolgaCodeError),
    #[error("Cant write to BLOB")]
    WriteToBlob,
}

impl GenerationError {
    /// Oracle error code: [Invalid number](https://docs.oracle.com/en/database/other-databases/timesten/22.1/error-reference/list-errors-and-warnings.html#GUID-B486A1C4-EF1D-4A65-9A89-7F32703995EB)
    const ERROR_NUMBER: i32 = 2623;

    fn raise_to_ora(&self, context: *mut OCIExtProcContext) {
        let err_text = self.to_string();
        let err_len = err_text.len();
        let err_ptr = err_text.into_bytes().leak().as_ptr() as *mut u8;

        unsafe {
            ociextp::ociepmsg(context, Self::ERROR_NUMBER, err_ptr, err_len);
        };
    }
}

impl From<ImageError> for GenerationError {
    fn from(value: ImageError) -> Self {
        Self::from(VolgaCodeError::from(value))
    }
}

#[cfg(all(test, feature = "test"))]
mod test {
    #![allow(clippy::unwrap_used)]

    use image::ImageFormat;
    use ociextp_mock::{self, OCIEXTPROC_SUCCESS, OracleMock};
    use volgacode::{CodeConfig, CodeCreator, CodeType};

    #[test]
    fn test() {
        let oracle = OracleMock::new();

        let code = "12345677654321\0";

        let correct_code = get_correct_bytes(code);

        let generation_result = super::generate_code(
            oracle.context.as_ptr().cast(),
            code.as_ptr().cast(),
            c"ITF".as_ptr().cast(),
            20,
            oracle.lob_locator.as_ptr().cast(),
        );

        assert_eq!(generation_result, OCIEXTPROC_SUCCESS);

        assert_eq!(correct_code.as_ref(), oracle.lob_locator.borrow().inner());

        oracle.free();
    }

    fn get_correct_bytes(data: &str) -> Box<[u8]> {
        CodeCreator::new(
            data,
            &CodeConfig::new_for(CodeType::Itf).with_size(Some(20)),
        )
        .generate_bytes(ImageFormat::Jpeg)
        .unwrap()
    }
}

#[cfg(doc)]
pub mod oracle {
    //! Инструкция подключения к Oracle
    //!
    //! Пример кода для подклюдчения внешней функции из документации:
    //!
    //! ```sql
    #![doc = include_str!("../examples/create_lib.sql")]
    //! ```
}
