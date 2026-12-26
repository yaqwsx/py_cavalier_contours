use std::path::{Path, PathBuf};

fn target_dir_from_out_dir(out_dir: &Path, target: &str) -> PathBuf {
    // OUT_DIR is <target-dir>[/<target-triple>]/<profile>/build/<package>/out, where the depth of
    // <package> depends on the Cargo version. Locate the "build" directory instead of counting.
    let profile_parent = out_dir
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .and_then(Path::parent)
        .expect("Cargo OUT_DIR did not contain the expected build directory");

    if profile_parent
        .file_name()
        .is_some_and(|name| name == target)
    {
        profile_parent
            .parent()
            .expect("Cargo target-triple directory did not have a parent")
            .to_path_buf()
    } else {
        profile_parent.to_path_buf()
    }
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-env-changed=CARGO_TARGET_DIR");

    let crate_dir =
        std::env::var("CARGO_MANIFEST_DIR").expect("Cargo did not set CARGO_MANIFEST_DIR");
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo did not set OUT_DIR"));
    let target = std::env::var("TARGET").expect("Cargo did not set TARGET");
    // Maturin picks up <target-dir>/header.h; without it, it would generate a header that lacks
    // the upstream FFI crate.
    let header_path = target_dir_from_out_dir(&out_dir, &target).join("header.h");

    // Generate bindings from both the upstream FFI crate and our local extensions
    let config = cbindgen::Config {
        usize_is_size_t: true,
        ..Default::default()
    };
    cbindgen::Builder::new()
        .with_config(config)
        .with_no_includes()
        .with_language(cbindgen::Language::C)
        .with_crate(crate_dir)
        .with_parse_deps(true)
        .with_parse_include(&["cavalier_contours_ffi"])
        .with_parse_extra_bindings(&["cavalier_contours_ffi"])
        .generate()
        .expect("Failed to generate the C header")
        .write_to_file(header_path);
}
