use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process;

use clap::Parser;
use rayon::iter::IntoParallelRefIterator;
use rayon::iter::ParallelIterator;
use volgacode::CodeConfig;

use volgacode::CodeCreator;
use volgacode::CodeSize;
use volgacode::CodeType;
use volgacode::VolgaCodeError;

fn main() {
    let cli = VolgaCodeCli::parse();

    if cli.data.len() > 1 && cli.name.is_some() {
        eprint!("You cant set filename for multiple codes");
        process::exit(1)
    }

    let config = CodeConfig {
        code_type: cli.r#type,
        size: cli.size,
    };

    if let Err(err) = fs::create_dir_all(&cli.folder) {
        print!("{err}");
        process::exit(1)
    };

    let generation_result = if cli.name.is_some() && cli.data.len() == 1 {
        generate_one(
            cli.data.first().unwrap(),
            &config,
            cli.folder.clone(),
            cli.name.as_ref(),
        )
    } else {
        generate(&cli.data, &config, &cli.folder, cli.no_multithread)
    };

    if let Err(err) = generation_result {
        print!("{err}");
        process::exit(1)
    }
}

fn generate<'a>(
    codes_data: &'a [String],
    config: &'a CodeConfig,
    out_folder: &'a Path,
    no_multithread: bool,
) -> Result<(), VolgaCodeError> {
    if no_multithread || codes_data.len() <= 10 {
        codes_data
            .iter()
            .try_for_each(|code| generate_one(code, config, out_folder.to_path_buf(), None))
    } else {
        codes_data
            .par_iter()
            .try_for_each(|code| generate_one(code, config, out_folder.to_path_buf(), None))
    }
}

fn generate_one<'a>(
    code_data: &'a str,
    config: &'a CodeConfig,
    mut out_folder: PathBuf,
    out_name: Option<&String>,
) -> Result<(), VolgaCodeError> {
    let data_code: CodeCreator<'a> = CodeCreator::new(code_data, config);

    match out_name {
        Some(name) => out_folder.push(name),
        None => out_folder.push(data_code.generate_name()),
    };

    data_code.generate_and_save(out_folder)
}

/// Program for barcode generation
///
/// Example usage:
///
/// `volgacodecli --data 12345677654321 --folder images --name my_code.png --size 50`
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct VolgaCodeCli {
    /// Code data for generation. Can accept multiple values
    ///
    /// Example: `volgacodecli -d 12345677654321 -d 76543211234567`
    #[arg(long, short, value_name = "DATA", required = true)]
    pub data: Vec<String>,

    /// Code type
    #[arg(long, short, default_value = "itf")]
    pub r#type: CodeType,

    /// Code height [pixels]
    #[arg(long, short, default_value = "50")]
    pub size: CodeSize,

    /// Output folder
    ///
    /// Generated file will have the name: "<code_type>_code_<code_data>.png"
    #[arg(long, short, default_value = "./volgacode_generated")]
    pub folder: PathBuf,

    /// Output filename
    ///
    /// Can used only for generation one code
    #[arg(long, short)]
    pub name: Option<String>,

    /// Disable multithreaded
    ///
    /// If the number of codes is > 10 then multithreaded mode is enabled.
    /// If you need to disable it, use this flag
    #[arg(long, short = 'N')]
    pub no_multithread: bool,
}
