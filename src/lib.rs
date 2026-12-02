//! Обертка для удобного создания штрих-кодов
#![deny(clippy::unwrap_used, clippy::expect_used)]
#![warn(missing_docs)]

mod barcode;
mod config;

use std::{fmt::Debug, io::Cursor, path::Path};

use barcoders::generators::image::Image;
use image::{DynamicImage, ImageError, ImageFormat};
use safename::PathError;
use thiserror::Error;

use crate::barcode::{Code39Barcode, Code128Barcode, Ean13, ItfBarcode};
pub use crate::config::{Code128Charset, CodeConfig, CodeType};

const TRIM_SYMBOLS: [char; 4] = ['\n', '\r', ' ', '\0'];
const MAX_DATA_LEN: usize = 30;

/// Создатель штрих-кодов
pub struct CodeGenerator<'a> {
    data: &'a str,
    code_config: &'a CodeConfig,
    generator: Box<dyn CodeGeneratorBackend<&'a str>>,
}

impl<'a> CodeGenerator<'a> {
    /// Создать новый создатель штрих кодов
    pub fn new(data: &'a str, code_config: &'a CodeConfig) -> Self {
        let generator: Box<dyn CodeGeneratorBackend<&'a str>> = match code_config.code_type() {
            CodeType::Itf => Box::new(ItfBarcode::new()),
            CodeType::Code128(code_type) => Box::new(Code128Barcode::new(code_type.to_owned())),
            CodeType::Code39 => Box::new(Code39Barcode),
            CodeType::Ean13 => Box::new(Ean13),
        };

        Self {
            data: data.trim_matches(TRIM_SYMBOLS),
            code_config,
            generator,
        }
    }

    /// Создать изображение
    pub fn generate_rgb(&self) -> Result<DynamicImage, VolgaCodeError> {
        self.generator.generate_image(self.data, self.code_config)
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
    pub fn generate_and_save<PathT>(&self, file: PathT) -> Result<(), VolgaCodeError>
    where
        PathT: AsRef<Path> + Debug,
    {
        let file = file
            .as_ref()
            .to_str()
            .unwrap_or_else(|| panic!("Cant convert path: {file:?} to str"));

        safename::validate_path(file)?;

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
        let prefix = format!("{}_code", self.code_config.code_type()).to_lowercase();
        let len = if self.data.len() <= MAX_DATA_LEN {
            self.data.len()
        } else {
            MAX_DATA_LEN
        };

        let filename = format!("{prefix}_{}.jpg", &self.data[..len]);
        let filename = safename::sanitize_file(filename)
            .unwrap_or_else(|err| panic!("Filename too long: {err}"));

        unsafe { String::from_utf8_unchecked(filename) }
    }
}

trait CodeGeneratorBackend<DataT>
where
    DataT: AsRef<str>,
{
    fn generate(&self, data: DataT) -> Result<Vec<u8>, VolgaCodeError>;

    fn generate_image(
        &self,
        data: DataT,
        config: &CodeConfig,
    ) -> Result<DynamicImage, VolgaCodeError> {
        let encoded = self.generate(data)?;

        let image = Image::png(config.size()).generate_buffer(encoded)?.into();

        Ok(image)
    }
}

/// Варианты ошибок создания кода
#[derive(Debug, Error)]
pub enum VolgaCodeError {
    /// Ошибка генерации изображения
    #[error("Generation error: {0}")]
    Generator(#[from] barcoders::error::Error),
    /// Ошибка создания JPEG из изображения или сохранения файла
    #[error("Image error: {0}")]
    ConvertToJpeg(#[from] ImageError),
    /// Неизвестный тип кода
    #[error("Unknown code type: {0}")]
    UnknownCodeType(String),
    /// Некорректное имя файла
    #[error("Filename error: {0}")]
    Path(#[from] PathError),
}

#[cfg(test)]
mod test {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn correct_jpg_generation() {
        let config = CodeConfig::new_for(CodeType::Itf);
        let code = CodeGenerator::new("12345678", &config);

        let data = code.generate_bytes(ImageFormat::Jpeg).unwrap();

        assert!(image::load_from_memory_with_format(data.as_ref(), ImageFormat::Jpeg).is_ok())
    }

    #[test]
    fn incorrect_itf_code() {
        let config = CodeConfig::new_for(CodeType::Itf);
        let code = CodeGenerator::new("1234e56fe78", &config);

        match code.generate_bytes(ImageFormat::Jpeg) {
            Ok(ok) => panic!("It should not return Ok: {ok:?}"),
            Err(VolgaCodeError::Generator(_)) => {}
            Err(err) => panic!("It returned incorrect Err: {err}"),
        }
    }

    #[test]
    fn name_generation() {
        const SHORT_NAME: &str = "12345678";
        const LONG_NAME: &str = "123456781234567812345678123456";
        let long_name = format!("{LONG_NAME}123456");
        let config = CodeConfig::new_for(CodeType::Itf);

        let short_code = CodeGenerator::new(SHORT_NAME, &config);
        let long_code = CodeGenerator::new(&long_name, &config);

        assert_eq!(
            short_code.generate_name(),
            format!("itf_code_{SHORT_NAME}.jpg")
        );
        assert_eq!(
            long_code.generate_name().as_str(),
            format!("itf_code_{LONG_NAME}.jpg")
        );
    }

    #[test]
    fn name_generation_with_incorrect_symbols() {
        const IN_NAME: &str = "*12345678*";
        const OUT_NAME: &str = "_12345678_";
        let config = CodeConfig::new_for(CodeType::Code128(Code128Charset::A));

        let short_code = CodeGenerator::new(IN_NAME, &config);

        assert_eq!(
            short_code.generate_name(),
            format!("code128a_code_{OUT_NAME}.jpg")
        );
    }
}
