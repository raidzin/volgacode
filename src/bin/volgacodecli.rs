use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::Arc;

use clap::Parser;
use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use volgacode::CodeConfig;

use volgacode::CodeType;
use volgacode::DEFAULT_CODE_SIZE;
use volgacode::DataCode;
use volgacode::VolgaCodeError;

fn main() {
    let cli = VolgaCodeCli::parse();

    let config = CodeConfig {
        code_type: cli.code_type.unwrap_or_default(),
        size: cli.code_size.unwrap_or(DEFAULT_CODE_SIZE),
    };

    let out_folder = cli.out_folder.unwrap_or(PathBuf::from("images"));
    if let Err(err) = fs::create_dir_all(&out_folder) {
        print!("{err}");
        process::exit(1)
    };

    if let Err(err) = generate(cli.code_data, config, out_folder, cli.multithread) {
        print!("{err}");
        process::exit(1)
    }
}

fn generate(
    codes_data: Vec<Arc<String>>,
    config: CodeConfig,
    out_folder: PathBuf,
    multithread: bool,
) -> Result<(), VolgaCodeError> {
    if multithread {
        codes_data
            .iter()
            .map(|code| generate_one(code, &config, &out_folder))
            .collect()
    } else {
        codes_data
            .par_iter()
            .map(|code| generate_one(code, &config, &out_folder))
            .collect()
    }
}

fn generate_one(
    code_data: &str,
    config: &CodeConfig,
    out_folder: &PathBuf,
) -> Result<(), VolgaCodeError> {
    let data_code = DataCode::new(code_data, &config);

    let mut file = out_folder.clone();
    file.push(data_code.generate_name());

    data_code.generate_and_save(file)
}

/// Program for generation
#[derive(Parser)]
#[command(version)]
pub struct VolgaCodeCli {
    /// Code data for generation
    #[arg(long, short, value_name = "DATA")]
    pub code_data: Vec<Arc<String>>,

    /// Code type
    #[arg(long)]
    pub code_type: Option<CodeType>,

    /// Code height (pixels)
    #[arg(long)]
    pub code_size: Option<u32>,

    /// Output folder
    #[arg(long)]
    pub out_folder: Option<PathBuf>,

    /// Use CPU multithreading
    #[arg(long, short)]
    pub multithread: bool,
}
