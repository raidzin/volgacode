use std::{
    borrow::Cow,
    fs,
    path::{Path, PathBuf},
    process,
};

use clap::Parser;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};
use volgacode::{CodeConfig, CodeCreator, CodeSize, CodeType, VolgaCodeError};

fn main() {
    if let Err(err) = generate(VolgaCodeCli::parse()) {
        eprintln!("{err}");
        process::exit(err.error_number())
    };
}

fn generate(cli: VolgaCodeCli) -> Result<(), VolgaCodeError> {
    if cli.data.len() > 1 && cli.name.is_some() {
        return Err(VolgaCodeError::Config(
            "You cant set filename for multiple codes".to_owned(),
        ));
    }

    let config = CodeConfig {
        code_type: cli.r#type,
        size: cli.size,
    };

    fs::create_dir_all(&cli.folder)?;

    if cli.name.is_some() && cli.data.len() == 1 {
        generate_one_named(
            cli.data.first().unwrap(),
            &config,
            cli.folder.clone(),
            cli.name.as_ref(),
        )
    } else {
        generate_many(&cli.data, &config, &cli.folder, cli.no_multithread)
    }
}

fn generate_many<'a>(
    codes_data: &'a [String],
    config: &'a CodeConfig,
    out_folder: &'a Path,
    no_multithread: bool,
) -> Result<(), VolgaCodeError> {
    if no_multithread || codes_data.len() <= 10 {
        codes_data
            .iter()
            .try_for_each(|code| generate_one(code, config, out_folder.to_path_buf()))
    } else {
        codes_data
            .par_iter()
            .try_for_each(|code| generate_one(code, config, out_folder.to_path_buf()))
    }
}

fn generate_one<'a>(
    code_data: &'a str,
    config: &'a CodeConfig,
    mut out_folder: PathBuf,
) -> Result<(), VolgaCodeError> {
    let data_code: CodeCreator<'a> = CodeCreator::new(code_data, config);

    out_folder.push(data_code.generate_name());

    data_code.generate_and_save(out_folder)
}

fn generate_one_named<'a>(
    code_data: &'a str,
    config: &'a CodeConfig,
    mut out_folder: PathBuf,
    out_name: Option<&String>,
) -> Result<(), VolgaCodeError> {
    let data_code: CodeCreator<'a> = CodeCreator::new(code_data, config);

    let filename = match out_name {
        Some(name) => {
            if name.contains(".jpg") {
                Cow::from(name)
            } else {
                Cow::from(format!("{name}.jpg"))
            }
        }
        None => Cow::from(data_code.generate_name()),
    };

    out_folder.push(filename.as_ref());

    data_code.generate_and_save(out_folder)
}

/// Program for barcode generation
///
/// Example usage:
///
/// `volgacodecli --data 12345677654321 --folder images --name my_code.jpg --size 50`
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
    /// Generated file will have the name: "<code_type>_code_<code_data>.jpg"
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

#[cfg(test)]
mod tests {
    use std::{
        env::temp_dir,
        fs::{self, File},
        io::BufReader,
        path::PathBuf,
    };

    #[cfg(feature = "bin-test")]
    use assert_cmd::Command;

    use crate::{VolgaCodeCli, generate};

    #[test]
    fn barcode_generation() {
        let mut temp = temp_dir();

        let cli = VolgaCodeCli {
            data: vec!["12345671234567".to_string()],
            r#type: volgacode::CodeType::Itf,
            size: Default::default(),
            folder: temp.clone(),
            name: None,
            no_multithread: false,
        };

        assert!(generate(cli).is_ok());

        temp.push("itf_code_12345671234567.jpg");

        assert_jpg_and_remove(temp);
    }

    #[cfg(feature = "bin-test")]
    const BIN_NAME: &str = "volgacodecli";

    #[test]
    #[cfg(feature = "bin-test")]
    fn bin_barcode_generation() {
        let mut temp = temp_dir();

        let args = [
            "--data",
            "12345671234567",
            "--folder",
            temp.to_str().unwrap(),
        ];

        let mut command = Command::cargo_bin(BIN_NAME).unwrap();
        command.args(args);
        command.assert().success();

        temp.push("itf_code_12345671234567.jpg");

        assert_jpg_and_remove(temp);
    }

    #[test]
    #[cfg(feature = "bin-test")]
    fn bin_barcode_generation_with_name() {
        let mut temp = temp_dir();

        let args = [
            "--data",
            "12345671234567",
            "--folder",
            temp.to_str().unwrap(),
            "--name",
            "my_image",
        ];

        let mut command = Command::cargo_bin(BIN_NAME).unwrap();
        command.args(args);
        command.assert().success();

        temp.push("my_image.jpg");

        assert_jpg_and_remove(temp);
    }

    #[test]
    #[cfg(feature = "bin-test")]
    fn bin_multiple_barcode_generation() {
        let mut temp1 = temp_dir();
        let mut temp2 = temp1.clone();

        let args = [
            "--data",
            "12345671234567",
            "--data",
            "76543217654321",
            "--folder",
            temp1.to_str().unwrap(),
        ];

        let mut command = Command::cargo_bin(BIN_NAME).unwrap();
        command.args(args);
        command.assert().success();

        temp1.push("itf_code_12345671234567.jpg");
        temp2.push("itf_code_76543217654321.jpg");

        assert_jpg_and_remove(temp1);
        assert_jpg_and_remove(temp2);
    }

    fn assert_jpg_and_remove(path: PathBuf) {
        assert!(path.is_file());
        assert!(
            image::load(
                BufReader::new(File::open(&path).unwrap()),
                image::ImageFormat::Jpeg
            )
            .is_ok()
        );

        fs::remove_file(path).unwrap();
    }
}
