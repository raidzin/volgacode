mod ora_bind;

use std::{
    ffi::{CStr, c_uchar, c_uint},
    io::Cursor,
    os::raw::{c_char, c_short, c_void},
    ptr,
};

use image::ImageFormat;
use volgacode::CodeConfig;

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
    if ora_context.is_null()
        || generated_code.is_null()
        || code_data_i == OCI_IND_NULL as i16
        || code_type_i == OCI_IND_NULL as i16
    {
        return OCIEXTPROC_ERROR;
    }

    if init_ora_env(ora_context).is_none() {
        return OCIEXTPROC_ERROR;
    }

    let data = unsafe {
        match CStr::from_ptr(code_data).to_str() {
            Ok(data) => data.to_owned(),
            Err(_) => return OCIEXTPROC_ERROR,
        }
    };

    let code_type = unsafe {
        let Ok(code_type_c_str) = CStr::from_ptr(code_type).to_str() else {
            return OCIEXTPROC_ERROR;
        };

        match code_type_c_str.try_into() {
            Ok(code_type) => code_type,
            Err(_) => return OCIEXTPROC_ERROR,
        }
    };

    let mut config = CodeConfig {
        code_type,
        ..Default::default()
    };

    if code_size != 0 {
        config.size = code_size;
    };

    let Ok(barcode_image) = volgacode::create_barcode(&data, config) else {
        return OCIEXTPROC_ERROR;
    };

    let mut image_buffer = Cursor::new(Vec::new());

    if barcode_image
        .write_to(&mut image_buffer, ImageFormat::Png)
        .is_err()
    {
        return OCIEXTPROC_ERROR;
    }
    let bytes = image_buffer.into_inner();

    unsafe {
        if ora_bind::OCILobWrite(
            ptr::null_mut(),
            ptr::null_mut(),
            generated_code,
            bytes.len() as *mut c_uint,
            1,
            bytes.as_ptr() as *mut c_void,
            bytes.len() as c_uint,
            OCI_ONE_PIECE as c_uchar,
            ptr::null_mut(),
            None,
            0,
            SQLCS_IMPLICIT as c_uchar,
        ) != OCIEXTPROC_SUCCESS
        {
            return OCIEXTPROC_ERROR;
        };
    };

    OCIEXTPROC_SUCCESS
}

fn init_ora_env(ora_context: *mut OCIExtProcContext) -> Option<()> {
    let env_result = unsafe {
        ora_bind::ociepgoe(
            ora_context,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };

    if env_result == OCIEXTPROC_SUCCESS {
        Some(())
    } else {
        None
    }
}
