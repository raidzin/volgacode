use std::str::Utf8Error;

use volgacode::VolgaCodeError;

pub enum CodeGenerationError {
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
