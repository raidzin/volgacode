mod ora_bind;

use std::{
    ffi::{CStr, c_char, c_short, c_uchar, c_uint, c_void},
    ptr,
    str::Utf8Error,
};

use image::ImageError;
use volgacode::{CodeConfig, CodeSize, VolgaCodeError};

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

fn _generate_code(
    ora_context: *mut OCIExtProcContext,
    code_data: *const c_char,
    code_data_i: c_short,
    code_type: *const c_char,
    code_type_i: c_short,
    code_size: c_uint,
    generated_code: *mut OCILobLocator,
) -> Result<(), GenerationError> {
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
        size: CodeSize::from(code_size),
    };

    volgacode::CodeCreator::new(data, &config)
        .generate_bytes()
        .map(|image_bytes| write_to_blob(image_bytes, generated_code, ora_context))?
}

/// Initiate oracle environment for OCI
fn init_ora_env(ora_context: *mut OCIExtProcContext) -> Result<(), GenerationError> {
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
fn write_to_blob(
    data: Box<[u8]>,
    blob_locator: *mut OCILobLocator,
    ora_context: *mut OCIExtProcContext,
) -> Result<(), GenerationError> {
    let mut len = data.len() as u32;
    let data_ptr = Box::into_raw(data);
    let ora_ptr = unsafe {
        let ora_ptr = ora_bind::ociepacm(ora_context, len as usize) as *mut u8;
        ptr::copy(data_ptr as *mut u8, ora_ptr, len as usize);

        drop(Box::from_raw(data_ptr));

        ora_ptr
    };

    unsafe {
        if ora_bind::OCILobWrite(
            ptr::null_mut(),
            ptr::null_mut(),
            blob_locator,
            &mut len as *mut u32,
            1,
            ora_ptr as *mut c_void,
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
    }
}

enum GenerationError {
    IncorrectArguments,
    InitEnv,
    NonUtf8(Utf8Error),
    VolgaCode(VolgaCodeError),
    WriteToBlob,
}

impl GenerationError {
    /// Oracle error code: [Invalid number](https://docs.oracle.com/en/database/other-databases/timesten/22.1/error-reference/list-errors-and-warnings.html#GUID-B486A1C4-EF1D-4A65-9A89-7F32703995EB)
    const ERROR_NUMBER: i32 = 2623;

    fn message(&self) -> String {
        match self {
            GenerationError::IncorrectArguments => "Incorrect arguments".to_owned(),
            GenerationError::InitEnv => "Cant init oracle env".to_owned(),
            GenerationError::NonUtf8(err) => format!("Incorrect data: {err}"),
            GenerationError::WriteToBlob => "Cant write to BLOB".to_owned(),
            GenerationError::VolgaCode(volga_code_error) => format!("{volga_code_error}"),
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

impl From<Utf8Error> for GenerationError {
    fn from(value: Utf8Error) -> Self {
        Self::NonUtf8(value)
    }
}

impl From<VolgaCodeError> for GenerationError {
    fn from(error: VolgaCodeError) -> Self {
        Self::VolgaCode(error)
    }
}

impl From<ImageError> for GenerationError {
    fn from(value: ImageError) -> Self {
        Self::VolgaCode(VolgaCodeError::from(value))
    }
}

#[cfg(all(test, feature = "test"))]
mod test {
    use std::slice;

    use mock_ociextp::{self, InOutRaw, OCIExtProcContext, OCILobLocator};
    use volgacode::{CodeConfig, CodeCreator, CodeSize, CodeType};

    use crate::ora_bind::OCIEXTPROC_SUCCESS;

    #[test]
    fn test() {
        let context = OCIExtProcContext::into_raw(OCIExtProcContext::new());
        let lob_locator = OCILobLocator::into_raw(OCILobLocator::new());

        let code = "12345677654321\0";

        let correct_code = get_correct_bytes(code);

        let generation_result = super::generate_code(
            context.cast(),
            code.as_ptr().cast(),
            1,
            c"ITF".as_ptr().cast(),
            1,
            20,
            lob_locator.cast(),
        );

        assert_eq!(generation_result, OCIEXTPROC_SUCCESS);

        let (_, lob_locator) = unsafe {
            (
                OCIExtProcContext::from_raw(context),
                OCILobLocator::from_raw(lob_locator),
            )
        };

        let (saved_ptr, saved_size) = lob_locator.inner();

        unsafe {
            assert_eq!(
                correct_code.as_ref(),
                slice::from_raw_parts(saved_ptr, saved_size)
            );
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
