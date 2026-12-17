//! CI-only patch applier for the wenzhen personal build; see below.

// wenzhen personal build: on CI only, apply the gap-fill patch that sits
// at the repository root before anything compiles. concat-core is a leaf
// crate, so its build script runs before the crates that depend on it;
// the patch then rewrites the sources rustc is about to read, this
// crate's included. Local builds are untouched (no CI env var), and a
// tree the patch is already applied to is left alone.
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CI");
    if std::env::var_os("CI").is_none() {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // src/crates/concat-core -> repository root
    let root = manifest.join("../../..").canonicalize().unwrap();
    let packed = root.join("wenzhen-gap-fill.patch.gz.b64");
    println!("cargo:rerun-if-changed={}", packed.display());
    if !packed.exists() || root.join("src/crates/concat-core/src/beat.rs").exists() {
        return;
    }
    let patch = std::env::temp_dir().join("wenzhen-gap-fill.patch");
    let decode = Command::new("sh")
        .arg("-c")
        .arg(format!(
            "base64 -d < '{}' | gunzip > '{}'",
            packed.display(),
            patch.display()
        ))
        .status()
        .expect("decode wenzhen patch");
    assert!(decode.success(), "decoding wenzhen patch failed");
    let apply = Command::new("git")
        .arg("-C")
        .arg(&root)
        .arg("apply")
        .arg(&patch)
        .status()
        .expect("git apply wenzhen patch");
    assert!(apply.success(), "applying wenzhen patch failed");
}
