use clap::ValueEnum;

const DEFAULT_SIZE: u32 = 50;

pub struct CodeConfig {
    pub code_type: CodeType,
    pub size: u32,
}

impl CodeConfig {
    pub fn new() -> Self {
        CodeConfig {
            code_type: Default::default(),
            size: DEFAULT_SIZE,
        }
    }
}

impl Default for CodeConfig {
    fn default() -> Self {
        CodeConfig::new()
    }
}

#[derive(Clone, ValueEnum, Default)]
pub enum CodeType {
    #[default]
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
