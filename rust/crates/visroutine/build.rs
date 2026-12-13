// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0
// Track: public (clean-room, from manuals)

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/gdbm_shim.c");
    if std::env::var("CARGO_FEATURE_GDBM").is_ok() {
        cc::Build::new()
            .file("src/gdbm_shim.c")
            .compile("visroutine_gdbm_shim");
        println!("cargo:rustc-link-lib=gdbm");
    }
}
