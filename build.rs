use std::{env, fs, io, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=src/windows/app.rc");
    println!("cargo:rerun-if-changed=src/windows/app.manifest");
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-env-changed=WINDRES_PREPROCESSOR");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = std::path::absolute(env::var_os("OUT_DIR").unwrap()).unwrap();
    let version = format!("{}.0", env!("CARGO_PKG_VERSION"));
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    for (bin, description) in [
        ("codex-theme-portable", "Codex Custom Theme Launcher"),
        ("codex-theme", "Codex Custom Theme Command Line"),
    ] {
        let rc = out.join(format!("{bin}.rc"));
        let resource = out.join(format!("{bin}.{}", if msvc { "res" } else { "o" }));
        let source = include_str!("src/windows/app.rc")
            .replace("@description@", description)
            .replace("@version@", &version)
            .replace("@numbers@", &version.replace('.', ","));
        fs::write(&rc, source).unwrap();
        let status = if msvc {
            Command::new("rc.exe").args(["/nologo", "/fo"]).arg(&resource).arg(rc).status()
        } else {
            let mut cmd = Command::new(env::var_os("WINDRES").unwrap_or_else(|| "windres".into()));
            if let Some(cpp) = env::var_os("WINDRES_PREPROCESSOR") {
                cmd.arg("--preprocessor").arg(cpp);
            }
            cmd.args(["-O", "coff", "-i"]).arg(rc).arg("-o").arg(&resource).status()
        };
        match status {
            Err(e) if e.kind() == io::ErrorKind::NotFound && env::var_os("WINDRES").is_none() => {
                println!("cargo:warning=No Windows resource compiler found. Omitting PE metadata.");
                return;
            }
            result => assert!(result.expect("Windows resource compiler").success(), "resource build failed"),
        }
        println!("cargo:rustc-link-arg-bin={bin}={}", resource.display());
    }
}
