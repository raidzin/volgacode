use barcoders::sym::tf::TF;

use crate::{CodeGenerator, VolgaCodeError};

pub struct ItfBarcode;

impl ItfBarcode {
    pub fn new() -> Self {
        ItfBarcode
    }
}

impl<'a> CodeGenerator<'a> for ItfBarcode {
    fn generate(&self, data: &str) -> Result<Vec<u8>, VolgaCodeError> {
        TF::interleaved(data)
            .map(|barcode| barcode.encode())
            .map_err(Into::into)
    }
}
