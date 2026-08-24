use barcoders::sym::tf::TF;

use crate::{CodeGenerator, GenerationError, config::CodeConfig};

pub struct ItfBarcode<'a> {
    data: &'a str,
    config: CodeConfig,
}

impl<'a> ItfBarcode<'a> {
    pub fn new(data: &'a str, config: CodeConfig) -> Self {
        ItfBarcode { data, config }
    }
}

impl<'a> CodeGenerator for ItfBarcode<'a> {
    fn generate(&self) -> Result<Vec<u8>, GenerationError> {
        let barcode = TF::interleaved(self.data)?;
        let encoded = barcode.encode();

        Ok(encoded)
    }

    fn config(&self) -> &CodeConfig {
        &self.config
    }
}
