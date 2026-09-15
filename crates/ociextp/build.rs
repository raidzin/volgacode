#![deny(clippy::unwrap_used, clippy::expect_used)]

fn main() {
    #[cfg(feature = "ora-bind")]
    if let Err(err) = ora_bindgen::main() {
        println!("cargo::error={err}")
    }
}

#[cfg(feature = "ora-bind")]
mod ora_bindgen {
    use std::{env, path::PathBuf};

    use bindgen::MacroTypeVariation;

    const GENERATED_FILE: &str = "src/ora_bind.rs";

    const ALLOWS: &str = "\
#![allow(
    unused,
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    clippy::upper_case_acronyms
)]
";

    #[cfg(target_os = "windows")]
    const USER_DIR: &str = env!("HOMEPATH");
    #[cfg(not(target_os = "windows"))]
    const USER_DIR: &str = env!("HOME");

    pub fn main() -> Result<(), &'static str> {
        check_clang()?;

        let ora_lib = get_ora_path().ok_or("Cant find instantclient path")?;
        let ora_header = get_ora_header().ok_or("Cant find ociextp.h path")?;

        bindgen::Builder::default()
            .header(ora_header.to_str().ok_or("incorrect instantclient path")?)
            .clang_arg(format!(
                "-I{}",
                ora_lib.to_str().ok_or("incorrect ociextp.h path")?
            ))
            .default_macro_constant_type(MacroTypeVariation::Signed)
            .clang_macro_fallback()
            .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
            .generate()
            .map_err(|_| "Unable to generate buildings")?
            .write_to_file(GENERATED_FILE)
            .map_err(|_| "Unable save bindings file")?;

        file_editor::Editor::open(GENERATED_FILE)
            .map_err(|_| "Cant edit target file")?
            .prepend(ALLOWS)
            .save()
            .map(|_| ())
            .map_err(|_| "Cant safe changed bindings file")
    }

    fn check_clang() -> Result<(), &'static str> {
        match env::var_os("LIBCLANG_PATH") {
            Some(path) => {
                if PathBuf::from(path)
                    .try_exists()
                    .map_err(|_| "Path not exists: LIBCLANG_PATH")?
                {
                    Ok(())
                } else {
                    Err("Incorrect Link")
                }
            }
            None => {
                let mut path = PathBuf::from(USER_DIR);

                path.push("lib");
                path.push("clang");
                path.push("bin");

                println!("cargo::warning=Search clang in {path:?}");

                if path.try_exists().is_ok_and(|e| e) {
                    unsafe { env::set_var("LIBCLANG_PATH", path) };
                    Ok(())
                } else {
                    Err("clang does not exist in HOME")
                }
            }
        }
    }

    fn get_ora_path() -> Option<PathBuf> {
        let mut path = match env::var("INSTANTCLIENT_PATH") {
            Ok(path) => PathBuf::from(path),
            Err(err) => {
                println!("cargo::warning=Cant use INSTANTCLIENT_PATH: {err}");
                println!("cargo::warning=Using HOME");
                let mut path = PathBuf::from(USER_DIR);
                path.push("lib");
                path.push("instantclient");
                path
            }
        };

        path.push("sdk");
        path.push("include");

        path.try_exists().ok().map(|_| path)
    }

    fn get_ora_header() -> Option<PathBuf> {
        let mut path = get_ora_path()?;
        path.push("ociextp.h");

        path.try_exists().ok().map(|_| path)
    }
}
