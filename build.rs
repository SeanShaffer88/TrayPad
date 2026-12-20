//! Embed the icon using the Windows SDK or the target's resource compiler.
//! Refuse a Windows build that would silently omit the icon.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn msvc_resource_compilers() -> Vec<PathBuf> {
    let mut programs = vec![PathBuf::from("rc.exe")];
    if let Some(root) = env::var_os("ProgramFiles(x86)") {
        let bin = PathBuf::from(root).join("Windows Kits").join("10").join("bin");
        if let Ok(children) = std::fs::read_dir(bin) {
            let mut versions: Vec<_> = children
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name();
                    let version: Vec<u32> = name
                        .to_str()?
                        .split('.')
                        .map(str::parse::<u32>)
                        .collect::<Result<_, _>>()
                        .ok()?;
                    if version.len() != 4 {
                        return None;
                    }
                    let rc = entry.path().join("x64").join("rc.exe");
                    rc.is_file().then_some((version, rc))
                })
                .collect();
            versions.sort_unstable_by(|a, b| b.0.cmp(&a.0));
            programs.extend(versions.into_iter().map(|(_, rc)| rc));
        }
    }
    programs
}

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
        let compiled = msvc_resource_compilers().iter().any(|compiler| {
            Command::new(compiler)
                .args(["/nologo", "/fo"])
                .arg(&res)
                .arg("traypad.rc")
                .status()
                .is_ok_and(|status| status.success())
        });
        if compiled {
            println!("cargo:rustc-link-arg={}", res.display());
        }
        compiled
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
        panic!("Could not embed the TrayPad icon. Install a Windows SDK resource compiler and retry.");
    }
}
