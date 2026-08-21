use barcoders::sym::tf::TF;

use crate::{CodeGenerator, GenerationError, config::CodeConfig};

pub struct ItfBarcode {
    data: String,
    config: CodeConfig,
}

impl ItfBarcode {
    pub fn new(data: impl AsRef<str>, config: CodeConfig) -> Self {
        ItfBarcode {
            data: data.as_ref().to_owned(),
            config,
        }
    }
}

impl CodeGenerator for ItfBarcode {
    fn generate(&self) -> Result<Vec<u8>, GenerationError> {
        let barcode = TF::interleaved(&self.data)?;
        let encoded = barcode.encode();

        Ok(encoded)
    }

    fn config(&self) -> &CodeConfig {
        &self.config
    }
}
