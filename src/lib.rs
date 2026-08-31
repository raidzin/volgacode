mod barcode;
mod config;

use std::fmt::Display;
use std::io::Cursor;
use std::path::Path;

use barcoders::generators::image::Image;
use image::{ImageError, ImageFormat, RgbaImage};

use crate::barcode::ItfBarcode;
pub use crate::config::{CodeConfig, CodeSize, CodeType, TryIntoCodeTypeError};

const TRIM_SYMBOLS: [char; 4] = ['\n', '\r', ' ', '\0'];

pub struct DataCode<'a> {
    data: &'a str,
    code_config: &'a CodeConfig,
    generator: Box<dyn CodeGenerator<'static>>,
}

impl<'a> DataCode<'a> {
    pub fn new(data: &'a str, code_config: &'a CodeConfig) -> Self {
        let generator = match code_config.code_type {
            CodeType::Itf => Box::new(ItfBarcode::new()),
        };

        Self {
            data: data.trim_matches(TRIM_SYMBOLS),
            code_config,
            generator,
        }
    }

    pub fn generate_rgba(&self) -> Result<RgbaImage, VolgaCodeError> {
        self.generator
            .generate_image(self.data, self.code_config.size)
    }

    pub fn generate_bytes(&self) -> Result<Box<[u8]>, VolgaCodeError> {
        let image = self.generate_rgba()?;
        let mut image_buffer = Cursor::new(Vec::new());

        image
            .write_to(&mut image_buffer, ImageFormat::Png)
            .map(|_| image_buffer.into_inner().into_boxed_slice())
            .map_err(Into::into)
    }

    pub fn generate_and_save<PathT: AsRef<Path>>(&self, file: PathT) -> Result<(), VolgaCodeError> {
        self.generate_rgba()?.save(file).map_err(Into::into)
    }

    pub fn generate_name(&self) -> String {
        let prefix = format!("{}_code", self.code_config.code_type).to_lowercase();

        format!("{prefix}_{}.png", self.data)
    }
}

trait CodeGenerator<'a> {
    fn generate(&self, data: &str) -> Result<Vec<u8>, VolgaCodeError>;

    fn generate_image(&self, data: &str, size: CodeSize) -> Result<RgbaImage, VolgaCodeError> {
        let encoded = self.generate(data)?;

        let image = Image::png(size.into());
        let image_buffer = image.generate_buffer(encoded)?;

        Ok(image_buffer)
    }
}

#[derive(Debug)]
pub enum VolgaCodeError {
    Generator(barcoders::error::Error),
    ConvertToPng(ImageError),
}

impl From<barcoders::error::Error> for VolgaCodeError {
    fn from(value: barcoders::error::Error) -> Self {
        VolgaCodeError::Generator(value)
    }
}

impl From<ImageError> for VolgaCodeError {
    fn from(value: ImageError) -> Self {
        Self::ConvertToPng(value)
    }
}

impl Display for VolgaCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VolgaCodeError::Generator(err) => write!(f, "Generation error: {err:?}"),
            VolgaCodeError::ConvertToPng(err) => write!(f, "Image error: {err}"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn correct_png_generation() {
        let config = CodeConfig::default();
        let code = DataCode::new("12345678", &config);

        let data = code.generate_bytes().unwrap();

        assert!(image::load_from_memory_with_format(data.as_ref(), ImageFormat::Png).is_ok())
    }

    #[test]
    fn incorrect_itf_code() {
        let config = CodeConfig::default();
        let code = DataCode::new("1234e56fe78", &config);

        match code.generate_bytes() {
            Ok(_) => panic!("It should not return Ok"),
            Err(VolgaCodeError::Generator(_)) => {}
            Err(_) => panic!("It should not return correct error"),
        }
    }
}
