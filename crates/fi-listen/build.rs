//! LAME asks which processor it runs on. On an Intel Mac the answer is in the
//! runtime of clang, which Rust does not link.

use std::env;
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let is = |name: &str, value: &str| env::var(name).is_ok_and(|v| v == value);
    if !(is("CARGO_CFG_TARGET_OS", "macos") && is("CARGO_CFG_TARGET_ARCH", "x86_64")) {
        return;
    }
    let said = Command::new("clang").arg("--print-resource-dir").output();
    match said.map(|said| String::from_utf8(said.stdout)) {
        Ok(Ok(folder)) if !folder.trim().is_empty() => {
            println!(
                "cargo::rustc-link-search=native={}/lib/darwin",
                folder.trim()
            );
            println!("cargo::rustc-link-lib=clang_rt.osx");
        }
        _ => println!("cargo::warning=clang does not say where its runtime is"),
    }
}
