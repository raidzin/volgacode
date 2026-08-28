#[cfg(feature = "cli")]
use clap::ValueEnum;

pub const DEFAULT_CODE_SIZE: u32 = 50;

#[derive(Debug)]
pub struct CodeConfig {
    pub code_type: CodeType,
    pub size: u32,
}

impl CodeConfig {
    pub fn new() -> Self {
        CodeConfig {
            code_type: Default::default(),
            size: DEFAULT_CODE_SIZE,
        }
    }
}

impl Default for CodeConfig {
    fn default() -> Self {
        CodeConfig::new()
    }
}

#[derive(Clone, Default, Debug, strum::Display)]
#[cfg_attr(feature = "cli", derive(ValueEnum))]
pub enum CodeType {
    #[default]
    Itf,
}

impl<'a> TryFrom<&'a str> for CodeType {
    type Error = TryIntoCodeTypeError<'a>;

    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "itf" => Ok(CodeType::Itf),
            _ => Err(TryIntoCodeTypeError::UnknownCodeType(value)),
        }
    }
}

pub enum TryIntoCodeTypeError<'a> {
    UnknownCodeType(&'a str),
}
