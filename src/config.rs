use std::str::FromStr;

#[cfg(feature = "cli")]
use clap::ValueEnum;

#[derive(Debug, Default)]
pub struct CodeConfig {
    pub code_type: CodeType,
    pub size: CodeSize,
}

impl CodeConfig {
    pub fn new() -> Self {
        Default::default()
    }
}

#[derive(Clone, Default, Debug, strum::Display)]
#[cfg_attr(feature = "cli", derive(ValueEnum))]
pub enum CodeType {
    /// ITF barcode
    #[default]
    Itf,
}

impl CodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            CodeType::Itf => "itf",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CodeSize(u32);

impl CodeSize {
    const DEFAULT_CODE_SIZE: u32 = 50;
}

impl From<CodeSize> for u32 {
    fn from(val: CodeSize) -> Self {
        val.0
    }
}

impl From<u32> for CodeSize {
    fn from(value: u32) -> Self {
        if value > 0 {
            CodeSize(value)
        } else {
            CodeSize::default()
        }
    }
}

#[cfg(feature = "cli")]
impl FromStr for CodeSize {
    type Err = <u32 as FromStr>::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

impl TryFrom<&str> for CodeSize {
    type Error = <u32 as FromStr>::Err;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Ok(Self(value.parse()?))
    }
}

impl Default for CodeSize {
    fn default() -> Self {
        Self(Self::DEFAULT_CODE_SIZE)
    }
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
