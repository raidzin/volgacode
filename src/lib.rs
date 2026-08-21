mod barcode;
mod config;

use std::fmt::Display;

use barcoders::generators::image::Image;
use image::RgbaImage;

pub use crate::config::CodeConfig;

pub fn create_barcode(
    data: &str,
    code_type: CodeType,
    code_config: CodeConfig,
) -> Result<RgbaImage, GenerationError> {
    match code_type {
        CodeType::Itf => {
            let generator = barcode::ItfBarcode::new(data, code_config);
            generator.generate_image()
        }
    }
}

pub enum CodeType {
    Itf,
}

impl TryFrom<&str> for CodeType {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "itf" => Ok(CodeType::Itf),
            _ => Err("Unknown code format".to_owned()),
        }
    }
}

pub trait CodeGenerator {
    fn generate(&self) -> Result<Vec<u8>, GenerationError>;

    fn config(&self) -> &CodeConfig;

    fn generate_image(&self) -> Result<RgbaImage, GenerationError> {
        let encoded = self.generate()?;

        let image = Image::png(self.config().size());
        let image = image.generate_buffer(encoded)?;

        Ok(image)
    }
}

#[derive(Debug)]
pub enum GenerationError {
    GeneratorError(barcoders::error::Error),
}

impl From<barcoders::error::Error> for GenerationError {
    fn from(value: barcoders::error::Error) -> Self {
        GenerationError::GeneratorError(value)
    }
}

impl Display for GenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
