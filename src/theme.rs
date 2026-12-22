//! 配色与主题：深海蓝-青绿（石油工程可信感）+ 暖金强调（油滴），浅色工作区。

use windui::prelude::*;

pub const C_BG: u32 = 0xF2F5F7;
pub const C_TITLE: u32 = 0xFFFFFF;
pub const C_CARD: u32 = 0xFFFFFF;
pub const C_BORDER: u32 = 0xDCE4EC;
pub const C_BORDER_SOFT: u32 = 0xE8EEF3;
pub const C_TEXT: u32 = 0x0F1F2E;
pub const C_SUB: u32 = 0x2B3D4F;
pub const C_MUTED: u32 = 0x64788C;
pub const C_FAINT: u32 = 0x8A9CAF;
pub const C_ACCENT: u32 = 0x0E7490;
pub const C_ACCENT_DARK: u32 = 0x0A5A70;
pub const C_ACCENT_SOFT: u32 = 0xE0F2F5;
pub const C_GOLD: u32 = 0xD97706;
pub const C_GOLD_SOFT: u32 = 0xFEF3C7;
pub const C_SIDEBAR: u32 = 0x0F2638;
pub const C_SIDEBAR_ITEM: u32 = 0x16344B;
pub const C_SIDEBAR_TEXT: u32 = 0xC9D6E3;
pub const C_SIDEBAR_MUTED: u32 = 0x6E8AA3;
pub const C_ERR: u32 = 0xB42318;
pub const C_ERR_SOFT: u32 = 0xFDECEA;
pub const C_OK: u32 = 0x0F766E;
pub const C_OK_SOFT: u32 = 0xD9F3EE;

pub fn color(hex: u32) -> Color {
    Color::hex(hex)
}

pub fn build_theme() -> Theme {
    let mut t = Theme::default();
    t.font_family = Some("Microsoft YaHei UI".into());
    t.palette.accent = Color::hex(C_ACCENT);
    t.palette.accent_hover = Color::hex(0x0C6A84);
    t.palette.accent_active = Color::hex(C_ACCENT_DARK);
    t.palette.on_accent = Color::WHITE;
    t.palette.accent_text = Some(Color::hex(C_ACCENT));
    t.palette.bg = Color::hex(C_BG);
    t.palette.surface = Color::WHITE;
    t.palette.surface_alt = Color::hex(0xF7FAFC);
    t.palette.border = Color::hex(C_BORDER);
    t.palette.text = Color::hex(C_TEXT);
    t.palette.text_muted = Color::hex(C_MUTED);
    t.form.label_size = Some(12.5);
    t.form.label_weight = Some(500);
    t.form.desc_size = Some(11.0);
    t.form.row_pad_y = Some(3);
    t
}