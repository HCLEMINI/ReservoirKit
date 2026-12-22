//! 应用状态：设置持久化、缩放档位、表单信号与计算结果模型。

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use windui::prelude::*;

use crate::tools::{tools, ToolSpec};

/// 界面缩放档位（绝对比例，最高 200%）；自动模式对应 `Settings::ui_scale == None`。
pub const ZOOM_LEVELS: [f32; 7] = [0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];

pub fn zoom_label(scale: f32) -> String {
    format!("{:.0}%", scale * 100.0)
}

#[derive(Clone, Debug)]
pub struct Settings {
    /// `None` = 自动（按屏幕 DPI、封顶 125%）；`Some(x)` = 固定比例（0.9–2.0）。
    pub ui_scale: Option<f32>,
    pub last_tool: usize,
}

fn state_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("ReservoirKit").join("state.txt"))
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings { ui_scale: None, last_tool: 0 };
        if let Some(path) = state_path() {
            if let Ok(txt) = fs::read_to_string(path) {
                for line in txt.lines() {
                    let line = line.trim();
                    if let Some(v) = line.strip_prefix("ui_scale=") {
                        if let Ok(x) = v.trim().parse::<f32>() {
                            if x.is_finite() && (0.5..=2.0).contains(&x) {
                                s.ui_scale = Some(x);
                            }
                        }
                    } else if let Some(v) = line.strip_prefix("tool=") {
                        if let Ok(i) = v.trim().parse::<usize>() {
                            if i < tools().len() {
                                s.last_tool = i;
                            }
                        }
                    }
                }
            }
        }
        // 调试/截图用临时覆盖（不落盘）：RESERVOIRKIT_UI_SCALE=1.5；RESERVOIRKIT_TOOL=12
        if let Ok(ov) = std::env::var("RESERVOIRKIT_UI_SCALE") {
            if let Ok(x) = ov.trim().parse::<f32>() {
                if x.is_finite() {
                    s.ui_scale = Some(x.clamp(0.5, 2.0));
                }
            }
        }
        if let Ok(ov) = std::env::var("RESERVOIRKIT_TOOL") {
            if let Ok(i) = ov.trim().parse::<usize>() {
                if i < tools().len() {
                    s.last_tool = i;
                }
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(path) = state_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let mut out = String::new();
        match self.ui_scale {
            Some(x) => out.push_str(&format!("ui_scale={x}\n")),
            None => out.push_str("ui_scale=auto\n"),
        }
        out.push_str(&format!("tool={}\n", self.last_tool));
        let _ = fs::write(path, out);
    }
}

/// 计算结果的一行：标签 / 值 / 单位 / 备注。
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub unit: String,
    pub note: String,
}

impl Row {
    pub fn new(label: impl Into<String>, value: impl Into<String>, unit: impl Into<String>) -> Row {
        Row { label: label.into(), value: value.into(), unit: unit.into(), note: String::new() }
    }
    pub fn note(mut self, note: impl Into<String>) -> Row {
        self.note = note.into();
        self
    }
}

/// 一个计算器的输出视图。
#[derive(Clone, Debug, PartialEq)]
pub struct CalcOut {
    pub ok: bool,
    pub main_label: String,
    pub main_value: String,
    pub main_unit: String,
    pub rows: Vec<Row>,
    pub tip: Option<String>,
}

impl CalcOut {
    pub fn ok(
        main_label: impl Into<String>,
        main_value: impl Into<String>,
        main_unit: impl Into<String>,
        rows: Vec<Row>,
    ) -> CalcOut {
        CalcOut {
            ok: true,
            main_label: main_label.into(),
            main_value: main_value.into(),
            main_unit: main_unit.into(),
            rows,
            tip: None,
        }
    }
    pub fn with_tip(mut self, tip: impl Into<String>) -> CalcOut {
        self.tip = Some(tip.into());
        self
    }
    pub fn err(msg: impl Into<String>) -> CalcOut {
        CalcOut {
            ok: false,
            main_label: String::new(),
            main_value: String::new(),
            main_unit: String::new(),
            rows: Vec::new(),
            tip: Some(msg.into()),
        }
    }
}

/// 自适应有效数字格式：整数/大数/小数各取合适位数。
pub fn fmt_num(x: f64) -> String {
    if !x.is_finite() {
        return "—".to_string();
    }
    let a = x.abs();
    if a == 0.0 {
        return "0".to_string();
    }
    if a >= 1.0e7 || a < 1.0e-4 {
        return format!("{:.4e}", x);
    }
    if a >= 10000.0 {
        format!("{:.0}", x)
    } else if a >= 1000.0 {
        format!("{:.1}", x)
    } else if a >= 100.0 {
        format!("{:.2}", x)
    } else if a >= 10.0 {
        format!("{:.3}", x)
    } else if a >= 1.0 {
        format!("{:.4}", x)
    } else {
        format!("{:.5}", x)
    }
}

#[derive(Clone)]
pub struct Shared(pub Rc<RefCell<Core>>);

impl Shared {
    pub fn new(core: Core) -> Shared {
        Shared(Rc::new(RefCell::new(core)))
    }
    pub fn core(&self) -> std::cell::Ref<'_, Core> {
        self.0.borrow()
    }
    pub fn core_mut(&self) -> std::cell::RefMut<'_, Core> {
        self.0.borrow_mut()
    }
    pub fn poke(&self) {
        self.0.borrow().redraw.update(|v| *v += 1);
    }
}

pub struct Core {
    pub settings: Settings,
    /// 当前生效的界面缩放（状态栏显示）。
    pub ui_scale: f32,
    pub zoom_text: Signal<String>,
    pub tool: Signal<usize>,
    pub result_ver: Signal<u64>,
    pub about_open: Signal<bool>,
    pub redraw: Signal<u64>,
    /// 每个工具、每个字段的输入信号（启动时一次性创建，切页重建不丢值）。
    pub inputs: Vec<Vec<Signal<String>>>,
    /// 每个工具当前结果。
    pub results: Vec<Signal<CalcOut>>,
    /// 每个工具最近一次点选的教材范例说明。
    pub example_note: Vec<Signal<String>>,
    // 状态栏自绘读数
    pub msg: RefCell<String>,
    pub mem_mb: Cell<f32>,
    pub fps: Cell<f32>,
    pub fps_frames: Cell<u32>,
    pub fps_window_start: Cell<Option<Instant>>,
    pub status_rect: Cell<Rect>,
}

impl Core {
    pub fn new(settings: Settings, initial_ui: f32) -> Core {
        let mut inputs = Vec::with_capacity(tools().len());
        let mut results = Vec::with_capacity(tools().len());
        let mut example_note = Vec::with_capacity(tools().len());
        for tool in tools().iter() {
            let sigs: Vec<Signal<String>> =
                tool.fields.iter().map(|f| signal(f.default.to_string())).collect();
            inputs.push(sigs);
            results.push(signal(CalcOut::err("等待计算")));
            example_note.push(signal(String::new()));
        }
        let tool_idx = settings.last_tool.min(tools().len().saturating_sub(1));
        Core {
            settings,
            ui_scale: initial_ui,
            zoom_text: signal(format!("{:.0}%", initial_ui * 100.0)),
            tool: signal(tool_idx),
            result_ver: signal(0u64),
            about_open: signal(false),
            redraw: signal(0u64),
            inputs,
            results,
            example_note,
            msg: RefCell::new(String::new()),
            mem_mb: Cell::new(crate::sys::private_mb()),
            fps: Cell::new(30.0),
            fps_frames: Cell::new(0),
            fps_window_start: Cell::new(None),
            status_rect: Cell::new(Rect::new(0, 0, 0, 0)),
        }
    }

    pub fn set_msg(&self, text: impl Into<String>) {
        *self.msg.borrow_mut() = text.into();
    }

    /// 当前工具索引。
    pub fn cur_tool(&self) -> usize {
        self.tool.get().min(tools().len() - 1)
    }

    /// 切换工具：更新持久化设置并同步状态栏消息。
    pub fn select_tool(&mut self, idx: usize) -> usize {
        let idx = idx.min(tools().len() - 1);
        self.tool.set(idx);
        self.settings.last_tool = idx;
        self.settings.save();
        let _ = self.results[idx].get();
        *self.msg.borrow_mut() = format!("已切换：{} · {}", tools()[idx].chapter, tools()[idx].title);
        idx
    }

    pub fn apply_ui_scale(&mut self, target: Option<f32>) -> f32 {
        let actual = windui::platform::win32::set_active_ui_scale(target)
            .unwrap_or_else(|| target.unwrap_or_else(windui::platform::win32::auto_ui_scale));
        self.ui_scale = actual;
        self.settings.ui_scale = target;
        self.settings.save();
        let label = zoom_label(actual);
        self.zoom_text.set(label.clone());
        *self.msg.borrow_mut() = if target.is_none() {
            format!("界面缩放：自动（{}，按屏幕 DPI 自适应）", label)
        } else {
            format!("界面缩放：{}", label)
        };
        actual
    }

    pub fn step_ui_scale(&mut self, dir: i32) -> f32 {
        let cur = self.ui_scale;
        let target = if dir > 0 {
            ZOOM_LEVELS.iter().copied().find(|&s| s > cur + 0.005)
        } else {
            ZOOM_LEVELS.iter().copied().rev().find(|&s| s < cur - 0.005)
        };
        match target {
            Some(t) => self.apply_ui_scale(Some(t)),
            None => {
                *self.msg.borrow_mut() = if dir > 0 {
                    "界面缩放已是最大档 200%（大窗口会占用更多内存）".to_string()
                } else {
                    "界面缩放已是最小档 90%".to_string()
                };
                cur
            }
        }
    }
}

/// 解析用户输入的数字：容忍千分位逗号、下划线与前后空白。
pub fn parse_num(s: &str) -> Result<f64, String> {
    let t = s.trim().replace([',', '_', ' '], "");
    if t.is_empty() {
        return Err("输入为空".to_string());
    }
    t.parse::<f64>().map_err(|_| format!("「{}」不是有效数字", s.trim()))
}

/// 读取某工具全部输入并求值，把结果写回 `results`、递增 `result_ver`。
pub fn compute_tool(shared: &Shared, idx: usize) -> bool {
    let tool: &'static ToolSpec = &tools()[idx];
    let raws: Vec<String> = {
        let c = shared.core();
        c.inputs[idx].iter().map(|s| s.get()).collect()
    };
    let out = match (tool.run)(&raws) {
        Ok(o) => o,
        Err(e) => CalcOut::err(e),
    };
    let ok = out.ok;
    let nrows = out.rows.len();
    let result_sig = { shared.core().results[idx].clone() };
    let old = result_sig.get();
    if old != out {
        result_sig.set(out);
    }
    let ver_sig = { shared.core().result_ver.clone() };
    ver_sig.update(|v| *v += 1);
    {
        let c = shared.core();
        if ok {
            c.set_msg(format!("已计算：{} · {} 项结果", tool.title, nrows + 1));
        } else {
            c.set_msg(format!("计算未完成：{}（请检查输入）", tool.title));
        }
    }
    ok
}

/// 重置某工具为默认参数并重算。
pub fn reset_tool(shared: &Shared, idx: usize) {
    let (defaults, note_sig, tool_title): (Vec<String>, Signal<String>, &'static str) = {
        let c = shared.core();
        (
            tools()[idx].fields.iter().map(|f| f.default.to_string()).collect(),
            c.example_note[idx].clone(),
            tools()[idx].title,
        )
    };
    {
        let c = shared.core();
        for (sig, v) in c.inputs[idx].iter().zip(defaults.iter()) {
            if sig.get() != *v {
                sig.set(v.clone());
            }
        }
    }
    note_sig.set(String::new());
    compute_tool(shared, idx);
    {
        let c = shared.core();
        c.set_msg(format!("已重置为默认参数：{}", tool_title));
    }
}

/// 填入某条教材范例（按字段 key 对齐）并立即计算。
pub fn apply_example(shared: &Shared, idx: usize, ex_i: usize) {
    let Some(ex) = tools()[idx].examples.get(ex_i) else { return };
    {
        let c = shared.core();
        for (key, val) in ex.pairs {
            if let Some(pos) = tools()[idx].fields.iter().position(|f| f.key == *key) {
                let sig = &c.inputs[idx][pos];
                if sig.get() != *val {
                    sig.set((*val).to_string());
                }
            }
        }
    }
    let note_sig = { shared.core().example_note[idx].clone() };
    note_sig.set(format!("{} · {}", ex.source, ex.expect));
    compute_tool(shared, idx);
}

/// 在档位表里把某工具轮换到下一个示例（用于「下一个范例」或快捷键）。
pub fn apply_example_by_idx(shared: &Shared, idx: usize, ex_i: usize) {
    apply_example(shared, idx, ex_i);
}


