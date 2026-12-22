//! 应用图标：exe 文件图标由 build.rs 把 assets/app.ico 编进资源；
//! 窗口/任务栏图标按 windui 请求的物理像素返回预缩放裸 RGBA（编译期静态字节，不运行时解码大图）。

use windui::prelude::{IconSource, WindowIcon};

const I16: &[u8] = include_bytes!("../assets/icon_16.rgba");
const I20: &[u8] = include_bytes!("../assets/icon_20.rgba");
const I24: &[u8] = include_bytes!("../assets/icon_24.rgba");
const I32: &[u8] = include_bytes!("../assets/icon_32.rgba");
const I40: &[u8] = include_bytes!("../assets/icon_40.rgba");
const I48: &[u8] = include_bytes!("../assets/icon_48.rgba");
const I64: &[u8] = include_bytes!("../assets/icon_64.rgba");

fn icon_at(px: u32) -> WindowIcon {
    let (w, bytes): (u32, &'static [u8]) = match px {
        0..=16 => (16, I16),
        17..=20 => (20, I20),
        21..=24 => (24, I24),
        25..=32 => (32, I32),
        33..=40 => (40, I40),
        41..=48 => (48, I48),
        _ => (64, I64),
    };
    WindowIcon::from_rgba(w, w, bytes.to_vec()).expect("内嵌图标尺寸与 RGBA 长度不匹配")
}

pub fn app_icon() -> IconSource {
    IconSource::sized(icon_at)
}