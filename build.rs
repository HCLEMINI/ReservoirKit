//! 构建脚本：把 `assets/app.ico` 编成资源文件并链进 exe（资源管理器 / 任务栏 / Alt-Tab 显示程序图标），
//! 同时嵌入 app.manifest（DPI PerMonitorV2 + Common Controls v6）。
//!
//! 路径含中文时 Windows SDK 的 rc.exe 可能失败，这里依次尝试 rc.exe / llvm-rc.exe，
//! 子进程输出必须吞掉（失败输出会粘住 cargo 指令）。

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn rc_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rc) = std::env::var("RC") {
        let p = PathBuf::from(rc);
        if p.is_file() {
            out.push(p);
        }
    }
    let kits = std::env::var("ProgramFiles(x86)")
        .or_else(|_| std::env::var("ProgramFiles"))
        .unwrap_or_else(|_| r"C:\Program Files (x86)".to_string());
    let bin = Path::new(&kits).join("Windows Kits").join("10").join("bin");
    if let Ok(rd) = std::fs::read_dir(&bin) {
        let mut versions: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("x64").join("rc.exe").is_file())
            .collect();
        versions.sort();
        if let Some(v) = versions.pop() {
            out.push(v.join("x64").join("rc.exe"));
        }
    }
    let llvm_rc = PathBuf::from(r"C:\llvm19\bin\llvm-rc.exe");
    if llvm_rc.is_file() {
        out.push(llvm_rc);
    }
    out
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg-bins=/MANIFESTUAC:level='asInvoker'");
    println!(
        "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
        manifest.join("app.manifest").display()
    );

    let ico = manifest.join("assets").join("app.ico");
    if !ico.is_file() {
        println!("cargo:warning=assets/app.ico 不存在，跳过 exe 图标嵌入");
        return;
    }
    let candidates = rc_candidates();
    if candidates.is_empty() {
        println!("cargo:warning=未找到 rc.exe / llvm-rc.exe，跳过 exe 图标嵌入");
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc_path = out.join("app_icon.rc");
    let res_path = out.join("app_icon.res");
    let ico_s = ico.display().to_string().replace('\\', "/");
    if let Err(e) = std::fs::write(&rc_path, format!("1 ICON \"{}\"\n", ico_s)) {
        println!("cargo:warning=写 app_icon.rc 失败：{e}");
        return;
    }
    for rc in &candidates {
        let _ = std::fs::remove_file(&res_path);
        let status = Command::new(rc)
            .arg("/nologo")
            .arg(format!("/fo{}", res_path.display()))
            .arg(&rc_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Ok(st) = status {
            if st.success() && res_path.is_file() {
                println!("cargo:rustc-link-arg-bins={}", res_path.display());
                return;
            }
        }
    }
    println!("cargo:warning=所有资源编译器都未能生成图标资源，exe 将没有文件图标");
}