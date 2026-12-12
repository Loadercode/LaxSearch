use std::{env, path::PathBuf, process::Command};
fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=installer/lax.ico");
    println!("cargo:rerun-if-changed=installer/lax.rc");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let rc = "installer/lax.rc";
    let (status, resource) = if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let resource = out.join("lax.res");
        (
            Command::new("rc.exe")
                .arg("/nologo")
                .arg("/fo")
                .arg(&resource)
                .arg(rc)
                .status(),
            resource,
        )
    } else {
        let resource = out.join("lax.o");
        let exe = env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
        let mut cmd = Command::new(exe);
        if let Ok(cpp) = env::var("WINDRES_CPP") {
            cmd.arg("--preprocessor").arg(cpp);
        }
        (
            cmd.args(["-O", "coff", "-i", rc, "-o"])
                .arg(&resource)
                .status(),
            resource,
        )
    };
    assert!(status
        .expect("Install Windows SDK (rc.exe) or MinGW windres")
        .success());
    println!("cargo:rustc-link-arg={}", resource.display());
}
