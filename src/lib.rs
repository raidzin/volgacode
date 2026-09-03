#![warn(missing_docs)]
//! Обертка для удобного создания штрих-кодов

mod barcode;
mod config;

use std::{
    fmt::Display,
    io::{self, Cursor},
    path::Path,
};

use barcoders::generators::image::Image;
use image::{DynamicImage, ImageError, ImageFormat};

use crate::barcode::ItfBarcode;
pub use crate::config::{CodeConfig, CodeSize, CodeType};

const TRIM_SYMBOLS: [char; 4] = ['\n', '\r', ' ', '\0'];
const MAX_DATA_LEN: usize = 30;

/// Создатель штрих-кодов
pub struct CodeCreator<'a> {
    data: &'a str,
    code_config: &'a CodeConfig,
    generator: Box<dyn CodeGenerator<'static>>,
}

impl<'a> CodeCreator<'a> {
    /// Создать новый создатель штрих кодов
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

    /// Создать изображение
    pub fn generate_rgb(&self) -> Result<DynamicImage, VolgaCodeError> {
        self.generator
            .generate_image(self.data, self.code_config.size)
    }

    /// Создать данные изображения изображения
    pub fn generate_bytes(&self, format: ImageFormat) -> Result<Box<[u8]>, VolgaCodeError> {
        let image = self.generate_rgb()?;
        let mut image_buffer = Cursor::new(Vec::new());

        image
            .write_to(&mut image_buffer, format)
            .map(|_| image_buffer.into_inner().into_boxed_slice())
            .map_err(Into::into)
    }

    /// Создать изображение и сохранить его в файл
    pub fn generate_and_save<PathT: AsRef<Path>>(
        &'a self,
        file: PathT,
    ) -> Result<(), VolgaCodeError> {
        self.generate_rgb()?
            .into_rgb8()
            .save(file)
            .map_err(Into::into)
    }

    /// Создать название для файла
    ///
    /// Алгоритм - _\<type\>\_code\_\<data\>.jpg
    ///
    /// - \<type\>: [`CodeType`] в нижнем регистре
    /// - \<data\>: Данные штрих-кода (максимум 30 символов)
    pub fn generate_name(&self) -> String {
        let prefix = format!("{}_code", self.code_config.code_type).to_lowercase();
        let len = if self.data.len() <= MAX_DATA_LEN {
            self.data.len()
        } else {
            MAX_DATA_LEN
        };

        format!("{prefix}_{}.jpg", &self.data[..len])
    }
}

trait CodeGenerator<'a> {
    fn generate(&self, data: &str) -> Result<Vec<u8>, VolgaCodeError>;

    fn generate_image(&self, data: &str, size: CodeSize) -> Result<DynamicImage, VolgaCodeError> {
        let encoded = self.generate(data)?;

        let image = Image::png(size.into()).generate_buffer(encoded)?.into();

        Ok(image)
    }
}
/// Варианты ошибок создания кода
#[derive(Debug)]
pub enum VolgaCodeError {
    /// Ошибка генерации изображения
    Generator(barcoders::error::Error),
    /// Ошибка создания JPEG из изображения или сохранения файла
    ConvertToJpeg(ImageError),
    /// Неизвестный тип кода
    UnknownCodeType(String),
    /// Ошибка ввода вывода
    Io(io::Error),
    /// Ошибка конфигурации
    Config(String),
}

#[cfg(feature = "cli")]
impl VolgaCodeError {
    /// Численный код ошибки
    ///
    /// Используется в исполняемом файле
    pub fn error_number(&self) -> i32 {
        match self {
            VolgaCodeError::Generator(_) => 1,
            VolgaCodeError::ConvertToJpeg(_) => 2,
            VolgaCodeError::UnknownCodeType(_) => 3,
            VolgaCodeError::Io(_) => 4,
            VolgaCodeError::Config(_) => 5,
        }
    }
}

impl From<barcoders::error::Error> for VolgaCodeError {
    fn from(value: barcoders::error::Error) -> Self {
        VolgaCodeError::Generator(value)
    }
}

impl From<ImageError> for VolgaCodeError {
    fn from(value: ImageError) -> Self {
        Self::ConvertToJpeg(value)
    }
}

impl From<io::Error> for VolgaCodeError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl Display for VolgaCodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Generator(err) => write!(f, "Generation error: {err:?}"),
            Self::ConvertToJpeg(err) => write!(f, "Image error: {err}"),
            Self::UnknownCodeType(unknown_code) => write!(f, "Unknown code type: {unknown_code}"),
            Self::Io(err) => write!(f, "Io error: {err}"),
            Self::Config(err) => write!(f, "Config error: {err}"),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn correct_jpg_generation() {
        let config = CodeConfig::default();
        let code = CodeCreator::new("12345678", &config);

        let data = code.generate_bytes(ImageFormat::Jpeg).unwrap();

        assert!(image::load_from_memory_with_format(data.as_ref(), ImageFormat::Jpeg).is_ok())
    }

    #[test]
    fn incorrect_itf_code() {
        let config = CodeConfig::default();
        let code = CodeCreator::new("1234e56fe78", &config);

        match code.generate_bytes(ImageFormat::Jpeg) {
            Ok(_) => panic!("It should not return Ok"),
            Err(VolgaCodeError::Generator(_)) => {}
            Err(_) => panic!("It should not return correct error"),
        }
    }

    #[test]
    fn test_name_generation() {
        const SHORT_NAME: &str = "12345678";
        const LONG_NAME: &str = "123456781234567812345678123456";
        let long_name = format!("{LONG_NAME}123456");
        let config = CodeConfig::default();

        let short_code = CodeCreator::new(SHORT_NAME, &config);
        let long_code = CodeCreator::new(&long_name, &config);

        assert_eq!(
            short_code.generate_name(),
            format!("itf_code_{SHORT_NAME}.jpg")
        );
        assert_eq!(
            long_code.generate_name().as_str(),
            format!("itf_code_{LONG_NAME}.jpg")
        );
    }
}
