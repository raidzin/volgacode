mod barcode;
mod config;

use std::fmt::Display;
use std::io::Cursor;

use barcoders::generators::image::Image;
use image::{ImageError, ImageFormat, RgbaImage};

pub use crate::config::CodeType;
pub use crate::config::{CodeConfig, DEFAULT_CODE_SIZE, TryIntoCodeTypeError};

const TRIM_SYMBOLS: [char; 4] = ['\n', '\r', ' ', '\0'];

pub fn create_barcode(data: &str, code_config: CodeConfig) -> Result<RgbaImage, VolgaCodeError> {
    match code_config.code_type {
        CodeType::Itf => {
            let generator = barcode::ItfBarcode::new(data.trim_matches(TRIM_SYMBOLS), code_config);
            generator.generate_image()
        }
    }
}

pub fn convert_to_image(image: RgbaImage) -> Result<Box<[u8]>, VolgaCodeError> {
    let mut image_buffer = Cursor::new(Vec::new());

    image
        .write_to(&mut image_buffer, ImageFormat::Png)
        .map(|_| image_buffer.into_inner().into_boxed_slice())
        .map_err(|err| err.into())
}

trait CodeGenerator {
    fn generate(&self) -> Result<Vec<u8>, VolgaCodeError>;

    fn config(&self) -> &CodeConfig;

    fn generate_image(&self) -> Result<RgbaImage, VolgaCodeError> {
        let encoded = self.generate()?;

        let image = Image::png(self.config().size);
        let image_buffer = image.generate_buffer(encoded)?;

        Ok(image_buffer)
    }
}

#[derive(Debug)]
pub enum VolgaCodeError {
    Generator(barcoders::error::Error),
    ConvertToPng,
}

impl From<barcoders::error::Error> for VolgaCodeError {
    fn from(value: barcoders::error::Error) -> Self {
        VolgaCodeError::Generator(value)
    }
}

impl From<ImageError> for VolgaCodeError {
    fn from(_: ImageError) -> Self {
        Self::ConvertToPng
    }
}

impl Display for VolgaCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
