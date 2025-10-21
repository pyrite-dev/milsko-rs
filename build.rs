use std::{
    env,
    path::{MAIN_SEPARATOR, Path, PathBuf},
    process::Command,
};

fn main() {
    let build_dir = PathBuf::from(&env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(&env::var("OUT_DIR").unwrap());
    let milsko_dir = build_dir.clone().join("milsko");

    let mut cmd = Command::new("make");
    let mut cmd = cmd.current_dir(milsko_dir.clone()).env("TARGET", "");
    #[cfg(debug_assertions)]
    {
        cmd = cmd.env("DEBUG", "1");
    }
    let out = cmd.output().unwrap();
    if out.stderr.len() != 0 {
        let err = std::str::from_utf8(&out.stderr).unwrap();
        if err.contains("error") {
            panic!("{:?}", err);
        }
    }

    bindgen::builder()
        .header(
            milsko_dir
                .clone()
                .join("include")
                .join("Mw")
                .join("Milsko.h")
                .to_string_lossy()
                .to_string(),
        )
        .blocklist_var("FP_NAN")
        .blocklist_var("FP_INFINITE")
        .blocklist_var("FP_ZERO")
        .blocklist_var("FP_SUBNORMAL")
        .blocklist_var("FP_NORMAL")
        .clang_arg(format!(
            "-I{}",
            milsko_dir
                .clone()
                .join("include")
                .to_string_lossy()
                .to_string()
        ))
        .generate()
        .unwrap()
        .write_to_file(
            Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap())
                .join("src")
                .join("ffi")
                .join("ffi.rs")
                .to_string_lossy()
                .to_string(),
        )
        .unwrap();

    // We want to copy the resulting library to the binary directory. Problem is, it could be a lot of things.
    // So we opt to be lazy instead and copy any file that isn't a folder, has an extension, and isn't a build artifact.
    for file in std::fs::read_dir(milsko_dir.clone().join("src")).unwrap() {
        if let Ok(file) = file {
            if file.file_type().unwrap().is_dir() {
                continue;
            }
            let file_name = file.file_name().to_string_lossy().to_string();
            if file_name.contains(".") {
                if !file_name.ends_with(".c")
                    && !file_name.ends_with(".h")
                    && !file_name.ends_with(".o")
                {
                    let path = file.path().to_string_lossy().to_string();
                    let nibble = path.split(MAIN_SEPARATOR).last().unwrap();

                    std::fs::copy(file.path(), out_dir.clone().join(nibble)).unwrap();
                }
            }
        }
    }

    println!(
        "cargo::rustc-link-search={}",
        milsko_dir.clone().join("src").to_string_lossy().to_string()
    );
    println!("cargo::rustc-link-lib=Mw");

    /*pub const FP_NAN: u32 = 0;
    pub const FP_INFINITE: u32 = 1;
    pub const FP_ZERO: u32 = 2;
    pub const FP_SUBNORMAL: u32 = 3;
    pub const FP_NORMAL: u32 = 4; */
}
