#![cfg_attr(all(not(debug_assertions), not(test)), windows_subsystem = "windows")]
//! ReservoirKit · 油藏工程计算器
//! 基于《油藏工程原理》（第三版，李传亮）的方法库；Rust + windui 0.40.0（软件光栅单缓冲）。
//!
//! 命令行（仅调试/验收用，不参与单实例仲裁）：
//!   --list           列出全部计算工具与字段
//!   --selftest       用每组默认参数与每个教材范例跑一遍计算并打印结果
//!   --screenshot …   windui 离屏截图模式

mod calc;
mod icon;
mod model;
mod sys;
mod theme;
mod tools;
mod ui;

use std::time::Duration;

use windui::prelude::*;

use model::{compute_tool, Core, Settings, Shared};
use tools::tools;
use ui::StatusBar;

fn cmd_list() {
    for (i, t) in tools().iter().enumerate() {
        println!("[{i}] {} / {}  ({})", t.chapter, t.title, t.duty);
        for f in t.fields {
            println!("      - {} = {} {}", f.key, f.default, f.unit);
        }
        for e in t.examples {
            println!("      * {} ({}) -> {}", e.title, e.source, e.expect);
        }
    }
}

fn cmd_selftest(shared: &Shared) {
    let mut ok = 0;
    let mut fail = 0;
    for (i, t) in tools().iter().enumerate() {
        // 默认参数
        let defaults: Vec<String> = t.fields.iter().map(|f| f.default.to_string()).collect();
        match (t.run)(&defaults) {
            Ok(o) => println!("OK   [{i:02}] {} [default] {} = {} {}", t.title, o.main_label, o.main_value, o.main_unit),
            Err(e) => {
                fail += 1;
                println!("FAIL [{i:02}] {} [default] {}", t.title, e);
            }
        }
        // 范例：fill → compute
        for (ei, _) in t.examples.iter().enumerate() {
            model::apply_example(shared, i, ei);
            let out = shared.core().results[i].get();
            if out.ok {
                ok += 1;
                println!(
                    "OK   [{i:02}] {} [{}] {} = {} {}",
                    t.title, t.examples[ei].source, out.main_label, out.main_value, out.main_unit
                );
            } else {
                fail += 1;
                println!(
                    "FAIL [{i:02}] {} [{}] {}",
                    t.title,
                    t.examples[ei].source,
                    out.tip.unwrap_or_default()
                );
            }
        }
    }
    println!("selftest: ok={ok}, fail={fail}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--list") {
        cmd_list();
        return;
    }
    let settings = Settings::load();
    // 界面缩放：设置里固定了比例就用它，否则「自动」= 按屏幕 DPI、高分屏封顶 125%。
    // 建窗前写入覆盖值；运行中的菜单 / 快捷键 / 标题栏按钮改缩放走 set_active_ui_scale。
    windui::platform::win32::set_ui_scale_override(settings.ui_scale);
    let initial_ui = settings
        .ui_scale
        .unwrap_or_else(windui::platform::win32::auto_ui_scale);

    let shared = Shared::new(Core::new(settings, initial_ui));
    if args.iter().any(|a| a == "--selftest") {
        cmd_selftest(&shared);
        return;
    }

    // 单实例：--screenshot 离屏验证不占实例锁；其余 GUI 启动先仲裁
    let is_screenshot = args.iter().any(|a| a == "--screenshot");
    if !is_screenshot {
        if !sys::acquire_instance() {
            // 已有实例：若首实例是 GUI（windui 单实例监听已就绪），转发参数并唤起窗口
            if windui::claim_instance(sys::APP_ID) == windui::InstanceRole::Handoff {
                std::process::exit(0);
            }
            std::process::exit(0);
        }
        if windui::claim_instance(sys::APP_ID) == windui::InstanceRole::Handoff {
            std::process::exit(0);
        }
    }

    // 启动时把每个工具按默认参数算一遍，首屏即有结果；再放欢迎消息
    for i in 0..tools().len() {
        compute_tool(&shared, i);
    }
    {
        let c = shared.core();
        c.set_msg(format!(
            "就绪 · {} 个计算工具 · 教材《油藏工程原理》第三版（李传亮）",
            tools().len()
        ));
    }

    let sh_single = shared.clone();
    let mut app = App::new("ReservoirKit", 1100, 690)
        .title(windui::ui::TextContent::from("ReservoirKit · 油藏工程计算器"))
        .icon(icon::app_icon())
        .theme(theme::build_theme())
        .frameless()
        .min_size(960, 600)
        .bg(theme::color(theme::C_BG))
        .escape_closes_window(false)
        .screenshot_from_args()
        .single_instance(sys::APP_ID, move |_argv| {
            let c = sh_single.core();
            c.set_msg("检测到重复启动，已唤起当前窗口");
            sh_single.poke();
        });

    let sh_close = shared.clone();
    app = app.on_close_request(move |_ctx| {
        sh_close.core().settings.save();
        true
    });

    let sh_key = shared.clone();
    app = app.on_shortcut(move |ctx, ev| ui::handle_shortcut(ctx, &ev, &sh_key));

    let sh_tick = shared.clone();
    app = app.on_interval(Duration::from_millis(1000), ui::make_interval(sh_tick));

    let _ = StatusBar { shared: shared.clone() };
    app = app.content(ui::build_root(shared.clone()));
    app.run();
}

