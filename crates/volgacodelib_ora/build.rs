use std::env;

use bindgen::{Builder, CargoCallbacks};

const GENERATED_FILE: &str = "src/ora_bind.rs";
const ORA_INCLUDE: &str = "ora_include";
const CLANG_PATH: &str = "C:\\Users\\goncharukak\\Downloads\\clang+llvm-22.1.0-x86_64-pc-windows-msvc\\clang+llvm-22.1.0-x86_64-pc-windows-msvc\\bin";
const ALLOWS: &str =
    "#![allow(unused, non_upper_case_globals, non_camel_case_types, non_snake_case)]\n";

fn main() {
    unsafe {
        env::set_var("LIBCLANG_PATH", &CLANG_PATH);
    }

    let bindings = Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{}", ORA_INCLUDE))
        .parse_callbacks(Box::new(CargoCallbacks::new()))
        .generate()
        .expect("Unable to generate buildings");

    bindings.write_to_file(GENERATED_FILE).unwrap();

    file_editor::Editor::open(GENERATED_FILE)
        .and_then(|mut editor| {
            editor.prepend(ALLOWS);
            editor.save().unwrap();
            Ok(())
        })
        .unwrap();
}
