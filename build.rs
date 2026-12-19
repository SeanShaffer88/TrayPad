//! Embed the app icon when a resource compiler is at hand.
//! Uses only the standard library. When no resource compiler is
//! found the build still succeeds, just without an embedded icon.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=traypad.rc");
    println!("cargo:rerun-if-changed=traypad.ico");
    let target = env::var("TARGET").unwrap_or_default();
    if !target.contains("windows") {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let ok = if target.contains("msvc") {
        let res = out_dir.join("traypad.res");
        Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("traypad.rc")
            .status()
            .map(|s| {
                if s.success() {
                    println!("cargo:rustc-link-arg={}", res.display());
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false)
    } else {
        let obj = out_dir.join("traypad-res.o");
        let attempts: Vec<(String, Vec<String>)> = vec![
            (
                "x86_64-w64-mingw32-windres".to_string(),
                vec![
                    "traypad.rc".to_string(),
                    "-O".to_string(),
                    "coff".to_string(),
                    "-o".to_string(),
                    obj.display().to_string(),
                ],
            ),
            (
                "llvm-windres".to_string(),
                vec![
                    "--target=x86_64-w64-mingw32".to_string(),
                    "traypad.rc".to_string(),
                    "-o".to_string(),
                    obj.display().to_string(),
                ],
            ),
        ];
        let mut done = false;
        for (program, args) in attempts {
            let ran = Command::new(&program)
                .args(&args)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ran {
                println!("cargo:rustc-link-arg={}", obj.display());
                done = true;
                break;
            }
        }
        done
    };
    if !ok {
        println!("cargo:warning=TrayPad icon not embedded: no resource compiler found");
    }
}
