use std::{env, path::Path};

fn main() {
    let src = Path::new("target/vail/src");
    assert!(
        src.join("vail.h").is_file(),
        "run cw-man-vail/fetch.sh first"
    );
    println!("cargo:rerun-if-changed={}", src.display());
    let mut c = cc::Build::new();
    c.std("c99");
    for unit in
        "api bcm chr cvd fe filt jbm jch jsd lng msg seg sig sigext spd sta wrd".split_whitespace()
    {
        c.file(src.join(format!("{unit}.c")));
    }
    if env::var("TARGET").unwrap() == "wasm32-unknown-unknown" {
        println!("cargo:rerun-if-env-changed=WASI_SYSROOT");
        println!("cargo:rerun-if-changed=no-trace.h");
        let root = env::var("WASI_SYSROOT").unwrap_or_else(|_| "/usr".into());
        c.flag("--target=wasm32-wasi")
            .flag(format!("--sysroot={root}"))
            .flag("-include")
            .flag("no-trace.h");
        c.compile("vail");
        println!("cargo:rustc-link-search=native={root}/lib/wasm32-wasi");
        println!("cargo:rustc-link-lib=static=c");
    } else {
        c.compile("vail");
        println!("cargo:rustc-link-lib=m");
    }
}
