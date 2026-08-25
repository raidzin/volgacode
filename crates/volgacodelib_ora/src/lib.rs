mod ora_bind;

use std::{
    ffi::{CStr, c_char, c_short, c_uchar, c_uint, c_void},
    ptr,
    str::Utf8Error,
};

use image::ImageError;
use volgacode::{CodeConfig, DEFAULT_CODE_SIZE, TryIntoCodeTypeError};

use crate::ora_bind::{
    OCI_IND_NULL, OCI_ONE_PIECE, OCIEXTPROC_ERROR, OCIEXTPROC_SUCCESS, OCIExtProcContext,
    OCILobLocator, SQLCS_IMPLICIT, sword,
};

#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn generate_code(
    ora_context: *mut OCIExtProcContext,
    code_data: *const c_char,
    code_data_i: c_short,
    code_type: *const c_char,
    code_type_i: c_short,
    code_size: c_uint,
    generated_code: *mut OCILobLocator,
) -> sword {
    match _generate_code(
        ora_context,
        code_data,
        code_data_i,
        code_type,
        code_type_i,
        code_size,
        generated_code,
    ) {
        Ok(_) => OCIEXTPROC_SUCCESS,
        Err(err) => {
            err.raise_to_ora(ora_context);
            OCIEXTPROC_ERROR
        }
    }
}

fn _generate_code<'a>(
    ora_context: *mut OCIExtProcContext,
    code_data: *const c_char,
    code_data_i: c_short,
    code_type: *const c_char,
    code_type_i: c_short,
    code_size: c_uint,
    generated_code: *mut OCILobLocator,
) -> Result<(), GenerationError<'a>> {
    if ora_context.is_null()
        || generated_code.is_null()
        || code_data_i == OCI_IND_NULL as i16
        || code_type_i == OCI_IND_NULL as i16
    {
        return Err(GenerationError::IncorrectArguments);
    }

    init_ora_env(ora_context)?;

    let data = unsafe { CStr::from_ptr(code_data).to_str()? };
    let code_type = unsafe { CStr::from_ptr(code_type).to_str()?.try_into()? };

    let config = CodeConfig {
        code_type,
        size: if code_size != 0 {
            code_size
        } else {
            DEFAULT_CODE_SIZE
        },
    };

    let image = volgacode::create_barcode(data, config)
        .and_then(|code| volgacode::convert_to_image(code))?;

    write_to_blob(&image, generated_code)
}

/// Initiate oracle environment for OCI
fn init_ora_env<'a>(ora_context: *mut OCIExtProcContext) -> Result<(), GenerationError<'a>> {
    unsafe {
        if ora_bind::ociepgoe(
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
fn write_to_blob<'a, 'b>(
    data: &'a [u8],
    blob_locator: *mut OCILobLocator,
) -> Result<(), GenerationError<'b>> {
    unsafe {
        if ora_bind::OCILobWrite(
            ptr::null_mut(),
            ptr::null_mut(),
            blob_locator,
            data.len() as *mut c_uint,
            1,
            data.as_ptr() as *mut c_void,
            data.len() as c_uint,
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
    }
}

enum GenerationError<'a> {
    IncorrectArguments,
    InitEnv,
    NonUtf8(Utf8Error),
    UnknownCodeType(&'a str),
    GenerateCode(String),
    ConvertToPng,
    WriteToBlob,
}

impl<'a> GenerationError<'a> {
    /// Oracle error code: [Invalid number](https://docs.oracle.com/en/database/other-databases/timesten/22.1/error-reference/list-errors-and-warnings.html#GUID-B486A1C4-EF1D-4A65-9A89-7F32703995EB)
    const ERROR_NUMBER: i32 = 2623;

    fn message(&self) -> String {
        match self {
            GenerationError::IncorrectArguments => "Incorrect arguments".to_owned(),
            GenerationError::InitEnv => "Cant init oracle env".to_owned(),
            GenerationError::NonUtf8(err) => format!("Incorrect data: {err}"),
            GenerationError::UnknownCodeType(code_type) => {
                format!("Unknown code_type: {code_type}")
            }
            GenerationError::GenerateCode(err) => format!("Cant generate code: {err}"),
            GenerationError::ConvertToPng => "Cant convert code to png".to_owned(),
            GenerationError::WriteToBlob => "Cant write to BLOB".to_owned(),
        }
    }

    fn raise_to_ora(&self, context: *mut OCIExtProcContext) {
        let message_bytes = self.message().into_bytes();

        unsafe {
            let ora_mem = ora_bind::ociepacm(context, message_bytes.len()) as *mut u8;
            ptr::copy(message_bytes.as_ptr(), ora_mem, message_bytes.len());

            ora_bind::ociepmsg(context, Self::ERROR_NUMBER, ora_mem, message_bytes.len());
        };
    }
}

impl<'a> From<Utf8Error> for GenerationError<'a> {
    fn from(value: Utf8Error) -> Self {
        Self::NonUtf8(value)
    }
}

impl<'a> From<volgacode::VolgaCodeError> for GenerationError<'a> {
    fn from(error: volgacode::VolgaCodeError) -> Self {
        match error {
            volgacode::VolgaCodeError::Generator(err) => Self::GenerateCode(format!("{err}")),
            volgacode::VolgaCodeError::ConvertToPng => Self::ConvertToPng,
        }
    }
}

impl<'a> From<TryIntoCodeTypeError<'a>> for GenerationError<'a> {
    fn from(value: TryIntoCodeTypeError<'a>) -> Self {
        match value {
            TryIntoCodeTypeError::UnknownCodeType(code_type) => Self::UnknownCodeType(code_type),
        }
    }
}

impl<'a> From<ImageError> for GenerationError<'a> {
    fn from(_: ImageError) -> Self {
        Self::ConvertToPng
    }
}
