use std::{fmt::Display, str::FromStr};

use crate::VolgaCodeError;

/// Параметры генерации кода
#[derive(Debug)]
pub struct CodeConfig {
    code_type: CodeType,
    size: CodeSize,
}

impl CodeConfig {
    /// Создать параметры по умолчанию для штрих-кода типа [CodeType]
    pub fn new_for(code_type: CodeType) -> Self {
        Self {
            code_type,
            size: CodeSize::default_for(code_type),
        }
    }
    /// Тип кода
    pub fn code_type(&self) -> &CodeType {
        &self.code_type
    }

    /// Размер кода в пикселях
    pub fn size(&self) -> u32 {
        self.size.into()
    }

    /// Установить размер кода
    pub fn with_size(mut self, size: Option<u32>) -> Self {
        match size {
            Some(size) if size > 0 => self.size = CodeSize(size),
            Some(incorrect_size) => panic!("Incorrect code size: {incorrect_size}"),
            None => (),
        };
        self
    }
}

/// Поддерживаемые типы штрих-кодов
#[derive(Clone, Copy, Default, Debug)]
#[non_exhaustive]
pub enum CodeType {
    /// ITF штрих-код
    #[default]
    Itf,
    /// Code128 штрих-код c набором символов [Code128Charset]
    Code128(Code128Charset),
    /// Code39 штрих-код
    Code39,
    /// EAN13 штрих-код
    ///
    /// Если предоставлено 13 символов сверяет контрольное число mod10,
    /// если 12 символов то вычисляет его
    Ean13,
}

impl Display for CodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CodeType::Itf => write!(f, "itf"),
            CodeType::Code128(charset) => {
                write!(f, "code128{}", charset.to_string().to_lowercase())
            }
            CodeType::Code39 => write!(f, "code39"),
            CodeType::Ean13 => write!(f, "ean13"),
        }
    }
}

impl FromStr for CodeType {
    type Err = VolgaCodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "itf" => Ok(CodeType::Itf),
            "code128a" => Ok(CodeType::Code128(Code128Charset::A)),
            "code128b" => Ok(CodeType::Code128(Code128Charset::B)),
            "code128c" => Ok(CodeType::Code128(Code128Charset::C)),
            "ean13" => Ok(CodeType::Ean13),
            _ => Err(VolgaCodeError::UnknownCodeType(value.to_owned())),
        }
    }
}

/// Набор символов Code128
#[derive(Debug, Clone, Copy, strum::Display, Default)]
pub enum Code128Charset {
    #[default]
    /// Символы в формате ASCII от 00 до 95, специальные символы и символы FNC 1-4
    A,
    /// Символы в формате ASCII от 32 до 127, специальные символы и символы FNC 1-4
    B,
    /// Числа от 00 до 99 и символ FNC 1
    C,
}

#[derive(Debug, Clone, Copy)]
struct CodeSize(u32);

impl CodeSize {
    pub fn default_for(code_type: CodeType) -> Self {
        match code_type {
            CodeType::Itf => Self(50),
            CodeType::Code128(_) => Self(75),
            CodeType::Code39 => Self(50),
            CodeType::Ean13 => Self(50),
        }
    }
}

impl From<CodeSize> for u32 {
    fn from(val: CodeSize) -> Self {
        val.0
    }
}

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
