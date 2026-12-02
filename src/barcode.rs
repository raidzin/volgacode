use barcoders::sym::{code39::Code39, code128::Code128, ean13::EAN13, tf::TF};

use crate::{CodeGeneratorBackend, VolgaCodeError, config::Code128Charset};

pub struct ItfBarcode;

impl ItfBarcode {
    pub fn new() -> Self {
        ItfBarcode
    }
}

impl<DataT> CodeGeneratorBackend<DataT> for ItfBarcode
where
    DataT: AsRef<str>,
{
    fn generate(&self, data: DataT) -> Result<Vec<u8>, VolgaCodeError> {
        TF::interleaved(data)
            .map(|barcode| barcode.encode())
            .map_err(Into::into)
    }
}

pub struct Code128Barcode(Code128Charset);

impl Code128Barcode {
    pub fn new(charset: Code128Charset) -> Self {
        Code128Barcode(charset)
    }

    /// Adds charset selection symbol for generation [code128][barcoders::sym::code128]
    fn add_charset(&self, mut data: String) -> String {
        let charset_marker = match self.0 {
            Code128Charset::A => 'À',
            Code128Charset::B => 'Ɓ',
            Code128Charset::C => 'Ć',
        };

        data.insert(0, charset_marker);

        data
    }
}

impl<DataT> CodeGeneratorBackend<DataT> for Code128Barcode
where
    DataT: AsRef<str>,
{
    fn generate(&self, data: DataT) -> Result<Vec<u8>, VolgaCodeError> {
        let data = self.add_charset(data.as_ref().into());

        Code128::new(data)
            .map(|barcode| barcode.encode())
            .map_err(Into::into)
    }
}

pub struct Ean13;

impl<DataT> CodeGeneratorBackend<DataT> for Ean13
where
    DataT: AsRef<str>,
{
    fn generate(&self, data: DataT) -> Result<Vec<u8>, VolgaCodeError> {
        EAN13::new(data)
            .map(|barcode| barcode.encode())
            .map_err(Into::into)
    }
}

pub struct Code39Barcode;

impl<DataT> CodeGeneratorBackend<DataT> for Code39Barcode
where
    DataT: AsRef<str>,
{
    fn generate(&self, data: DataT) -> Result<Vec<u8>, VolgaCodeError> {
        Code39::new(data)
            .map(|barcode| barcode.encode())
            .map_err(Into::into)
    }
}
