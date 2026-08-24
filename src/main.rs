use std::path::PathBuf;

use clap::Parser;
use volgacode::CodeConfig;

use volgacode::CodeType;

const DEFAULT_IMAGE_PATH: &str = "generated_code.png";

fn main() {
    let cli = VolgaCodeCli::parse();

    let path = cli.out_file.unwrap_or(PathBuf::from(DEFAULT_IMAGE_PATH));

    let mut config = CodeConfig::default();

    if let Some(code_type) = cli.code_type {
        config.code_type = code_type;
    }

    if let Some(code_size) = cli.code_size {
        config.size = code_size
    }

    let image = volgacode::create_barcode(&cli.code_data, config).unwrap();

    image.save(path).unwrap();
}

#[derive(Parser)]
#[command(version)]
pub struct VolgaCodeCli {
    #[arg(value_name = "DATA", help = "Данные для генерации")]
    pub code_data: String,

    #[arg(long, help = "Тип кода")]
    pub code_type: Option<CodeType>,

    #[arg(long, help = "Высота кода в пикселях")]
    pub code_size: Option<u32>,

    #[arg(long, help = "Выходной файл")]
    pub out_file: Option<PathBuf>,
}
