use std::{env, path::PathBuf};

#[cfg(target_os = "windows")]
const USER_DIR: &str = env!("HOMEPATH");
#[cfg(not(target_os = "windows"))]
const USER_DIR: &str = env!("HOME");

fn main() {
    if env::var("CARGO_FEATURE_TEST").is_ok() {
        println!("cargo::warning=Skip OCI linking");
        return;
    }

    let oci_sdk_path = match get_ora_path() {
        Ok(path) => path,
        Err(err) => {
            println!("cargo::error={err}");
            return;
        }
    };

    println!("cargo:rustc-link-search=native={oci_sdk_path}");
    println!("cargo:rustc-link-lib=dylib=oci");
}

fn get_ora_path() -> Result<String, &'static str> {
    let path = match env::var("OCI_SDK_PATH") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            let mut path = PathBuf::from(USER_DIR);
            path.push("lib");
            path.push("instantclient");
            path.push("sdk");
            path.push("lib");
            path.push("msvc");
            path
        }
    };

    if path.exists() {
        Ok(path.to_string_lossy().to_string())
    } else {
        println!("cargo::warning=Search SDK in: {}", path.to_str().unwrap());
        Err("OCI SDK not found")
    }
}
