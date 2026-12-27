fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos") {
        mac();
    }
    tauri_build::build()
}

/// Compiles mac/glance.swift into a library and links it.
fn mac() {
    use std::{env::var, process::Command};
    println!("cargo:rerun-if-changed=mac/glance.swift");
    let xcrun = |args: &[&str]| {
        let out = Command::new("xcrun").args(args).output().expect("Xcode's tools are needed");
        String::from_utf8(out.stdout).expect("a path").trim().to_string()
    };
    let swiftc = xcrun(&["--sdk", "macosx", "-f", "swiftc"]);
    let sdk = xcrun(&["--sdk", "macosx", "--show-sdk-path"]);
    let out = var("OUT_DIR").unwrap();
    let arch = if var("CARGO_CFG_TARGET_ARCH").unwrap() == "aarch64" { "arm64" } else { "x86_64" };
    let mut compile = Command::new(&swiftc);
    compile.args(["-emit-library", "-static", "-parse-as-library", "-swift-version", "5", "-module-name", "GlanceMac", "-sdk", &sdk]);
    compile.args(["-target", &format!("{arch}-apple-macos14.0"), "-o", &format!("{out}/libglance_mac.a"), "mac/glance.swift"]);
    compile.args(if var("PROFILE").unwrap() == "debug" { ["-Onone", "-DDEBUG"] } else { ["-O", "-whole-module-optimization"] });
    assert!(compile.status().expect("swiftc runs").success(), "mac/glance.swift does not compile");
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-search=native={sdk}/usr/lib/swift");
    println!("cargo:rustc-link-search=native={}", swiftc.replace("/bin/swiftc", "/lib/swift/macosx"));
    println!("cargo:rustc-link-lib=static=glance_mac");
}
