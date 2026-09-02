use std::env;

use bindgen::MacroTypeVariation;

const GENERATED_FILE: &str = "src/ora_bind.rs";

const OCIEXTP_LIB: &str = "C:\\libs\\instantclient_23_26\\sdk\\include\\ociextp.h";
const ORA_INCLUDE: &str = "C:\\libs\\instantclient_23_26\\sdk\\include";
const OCI_LIB_PATH: &str = "C:\\libs\\instantclient_23_26\\sdk\\lib\\msvc";
const CLANG_PATH: &str = "C:\\libs\\clang+llvm-22.1.0-x86_64-pc-windows-msvc\\bin";

const ALLOWS: &str = "\
#![allow(
    unused,
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    clippy::upper_case_acronyms
)]
";

fn main() {
    println!("cargo::rerun-if-changed={OCIEXTP_LIB}");

    unsafe {
        env::set_var("LIBCLANG_PATH", CLANG_PATH);
    }

    bindgen::Builder::default()
        .header(OCIEXTP_LIB)
        .clang_arg(format!("-I{}", ORA_INCLUDE))
        .default_macro_constant_type(MacroTypeVariation::Signed)
        .clang_macro_fallback()
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate buildings")
        .write_to_file(GENERATED_FILE)
        .unwrap();

    file_editor::Editor::open(GENERATED_FILE)
        .map(|mut editor| {
            editor.prepend(ALLOWS);
            editor.save().expect("Cant save changed file");
        })
        .expect("Cant edit target file");

    if env::var("CARGO_FEATURE_TEST").is_err() {
        println!("cargo:rustc-link-search=native={OCI_LIB_PATH}");
        println!("cargo:rustc-link-lib=dylib=oci");
    }
}
