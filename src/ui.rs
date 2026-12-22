//! 界面层：自绘标题栏 + 深色章节侧栏 + 计算器页（输入/范例/结果/公式）+ 自绘状态栏。
//! 状态栏呼吸灯由自绘控件按 30 FPS 节拍精确调度（`anim::request_repaint_in_after`），
//! 刷新帧率稳定在约 30 FPS；状态栏里的内存/帧率文字每秒才刷新一次，避免数字跳动晃眼。

use std::time::{Duration, Instant};

use windui::anim::clock_ms;
use windui::core::{EventCtx, Widget};
use windui::event::{Key, KeyEvent, MenuRequest, ShortcutCtx};
use windui::geometry::Point;
use windui::prelude::*;
use windui::render::{Canvas, Paint};
use windui::style::Style;
use windui::text::{TextEngine, TextStyle};
use windui::ui::TextContent;

use crate::model::{
    apply_example, compute_tool, reset_tool, zoom_label, CalcOut, Core, Row, Shared, ZOOM_LEVELS,
};
use crate::theme::*;
use crate::tools::{tools, ExamplePreset, FieldSpec, ToolSpec};

const REFRESH_MS: u64 = 32; // 动画节拍目标 30 FPS（32 ms + 调度开销 ≈ 33.3 ms，实测 30.0 FPS）
const STATUS_TEXT_SECS: f32 = 1.0; // 内存 / 帧率文字每 1 s 才更新一次，避免数字跳动晃眼

fn pf(hex: u32) -> Paint {
    Paint::fill(Color::hex(hex))
}

// ------------------------------------------------------------------ //
//  标题栏
// ------------------------------------------------------------------ //

fn build_menu_items(shared: Shared) -> Vec<MenuItem> {
    let mut items: Vec<MenuItem> = Vec::new();
    {
        let cur_eff = shared.core().ui_scale;
        let cur_sel = shared.core().settings.ui_scale;
        let mut subs: Vec<MenuItem> = Vec::new();
        {
            let sh = shared.clone();
            subs.push(MenuItem::run(
                "放大  (Ctrl+=)",
                move |ctx| {
                    sh.core_mut().step_ui_scale(1);
                    sh.poke();
                    ctx.mark_dirty_all();
                },
                false,
            ));
        }
        {
            let sh = shared.clone();
            subs.push(MenuItem::run(
                "缩小  (Ctrl+-)",
                move |ctx| {
                    sh.core_mut().step_ui_scale(-1);
                    sh.poke();
                    ctx.mark_dirty_all();
                },
                false,
            ));
        }
        {
            let sh = shared.clone();
            subs.push(
                MenuItem::run(
                    "自动（Ctrl+0，按屏幕 DPI 自适应）",
                    move |ctx| {
                        sh.core_mut().apply_ui_scale(None);
                        sh.poke();
                        ctx.mark_dirty_all();
                    },
                    false,
                )
                .check(cur_sel.is_none()),
            );
        }
        subs.push(MenuItem::separator());
        for &lvl in ZOOM_LEVELS.iter() {
            let sh = shared.clone();
            let checked = cur_sel.is_some_and(|v| (v - lvl).abs() < 0.005);
            subs.push(
                MenuItem::run(
                    zoom_label(lvl),
                    move |ctx| {
                        sh.core_mut().apply_ui_scale(Some(lvl));
                        sh.poke();
                        ctx.mark_dirty_all();
                    },
                    false,
                )
                .check(checked),
            );
        }
        items.push(MenuItem::submenu(
            format!("界面缩放（{}）", zoom_label(cur_eff)),
            subs,
        ));
    }
    items.push(MenuItem::separator());
    {
        let sh = shared.clone();
        items.push(MenuItem::run(
            "使用说明 / 关于",
            move |ctx| {
                sh.core().about_open.set(true);
                ctx.mark_layout_dirty();
                ctx.mark_dirty_all();
            },
            false,
        ));
    }
    {
        let sh = shared.clone();
        items.push(MenuItem::run(
            "退出",
            move |ctx| {
                sh.core().settings.save();
                ctx.request_close();
            },
            false,
        ));
    }
    items
}

fn build_title_bar(shared: Shared) -> Element {
    let zoom_text = shared.core().zoom_text.clone();

    let sh_out = shared.clone();
    let zoom_out = Element::icon_button("−".to_string())
        .size(26, 26)
        .fg(color(C_SUB))
        .tooltip("缩小界面（Ctrl+-）")
        .on_click(move |ctx| {
            sh_out.core_mut().step_ui_scale(-1);
            sh_out.poke();
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });
    let sh_in = shared.clone();
    let zoom_in = Element::icon_button("+".to_string())
        .size(26, 26)
        .fg(color(C_SUB))
        .tooltip("放大界面（Ctrl+=），最高 200%")
        .on_click(move |ctx| {
            sh_in.core_mut().step_ui_scale(1);
            sh_in.poke();
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });
    let sh_auto = shared.clone();
    let zoom_auto = Element::button("自动")
        .small()
        .neutral()
        .outline_soft()
        .corner(8.0)
        .tooltip("按屏幕 DPI 自适应（高分屏封顶 125%）")
        .on_click(move |ctx| {
            sh_auto.core_mut().apply_ui_scale(None);
            sh_auto.poke();
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });

    let zoom_pill = Element::row()
        .bg(color(0xEEF3F7))
        .corner(16.0)
        .padding_xy(4, 2)
        .cross(Align::Center)
        .spacing(2)
        .child(zoom_out)
        .child(
            Element::label_signal(zoom_text)
                .font_size(11.5)
                .font_weight(600)
                .fg(color(C_SUB))
                .width(44)
                .text_align(Align::Center),
        )
        .child(zoom_in)
        .child(zoom_auto);

    let sh_menu = shared.clone();
    let menu_btn = Element::button("菜单 ▾")
        .small()
        .neutral()
        .outline_soft()
        .corner(8.0)
        .on_click(move |ctx| {
            let items = build_menu_items(sh_menu.clone());
            let mut req = MenuRequest::below(ctx.bounds(), items);
            req.click_through = false;
            ctx.show_menu_request(req);
        });

    Element::row()
        .width_match()
        .height(54)
        .cross(Align::Center)
        .window_drag()
        .padding_edges(Insets::new(14, 0, 0, 0))
        .spacing(9)
        .child(
            Element::image_bytes(include_bytes!("../assets/app-icon-64.png"))
                .width(28)
                .height(28),
        )
        .child(
            Element::label("ReservoirKit")
                .font_size(16.5)
                .font_weight(700)
                .fg(color(C_TEXT)),
        )
        .child(
            Element::label("油藏工程计算器")
                .font_size(10.5)
                .font_weight(700)
                .fg(color(C_ACCENT))
                .padding_xy(8, 3)
                .bg(color(C_ACCENT_SOFT))
                .corner(6.0),
        )
        .child(
            Element::label("《油藏工程原理》第三版 · 方法库")
                .font_size(11.0)
                .fg(color(C_FAINT))
                .padding_edges(Insets::new(4, 0, 0, 0)),
        )
        .child(Element::flex_spacer())
        .child(
            Element::row()
                .cross(Align::Center)
                .spacing(8)
                .padding_edges(Insets::new(0, 0, 8, 0))
                .child(zoom_pill)
                .child(menu_btn),
        )
        .child(
            Element::row()
                .cross(Align::Center)
                .child(Element::window_button(WindowButtonKind::Minimize))
                .child(Element::window_button(WindowButtonKind::Maximize))
                .child(Element::window_button(WindowButtonKind::Close)),
        )
}

// ------------------------------------------------------------------ //
//  侧栏（章节分组 + 工具条目，switcher 按当前工具重建以高亮）
// ------------------------------------------------------------------ //

fn build_nav_list(shared: Shared, sel: usize) -> Element {
    let mut out: Vec<Element> = Vec::new();
    let mut last_chapter = "";
    for (i, tool) in tools().iter().enumerate() {
        if tool.chapter != last_chapter {
            last_chapter = tool.chapter;
            out.push(
                Element::row()
                    .width_match()
                    .padding_edges(Insets::new(10, if i == 0 { 6 } else { 14 }, 8, 4))
                    .child(
                        Element::label(tool.chapter)
                            .font_size(10.5)
                            .font_weight(700)
                            .fg(color(C_SIDEBAR_MUTED)),
                    ),
            );
        }
        let selected = i == sel;
        let sh = shared.clone();
        let item = Element::row()
            .width_match()
            .clickable()
            .padding_edges(Insets::new(10, 8, 8, 8))
            .corner(8.0)
            .cross(Align::Center)
            .spacing(8)
            .bg(if selected { color(C_ACCENT) } else { Color::rgba(0, 0, 0, 0) })
            .child(
                Element::leaf()
                    .size(3, 14)
                    .corner(1.5)
                    .bg(if selected { color(0xFBBF24) } else { Color::rgba(0, 0, 0, 0) }),
            )
            .child(
                Element::label(tool.title)
                    .font_size(12.5)
                    .font_weight(if selected { 700 } else { 500 })
                    .fg(if selected { Color::WHITE } else { color(C_SIDEBAR_TEXT) })
                    .max_lines(1)
                    .weight(1.0),
            );
        let item = item.on_click(move |ctx| {
            {
                let mut c = sh.core_mut();
                c.select_tool(i);
            }
            sh.poke();
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });
        out.push(item);
    }
    Element::col().width_match().spacing(2).children(out)
}

fn build_sidebar(shared: Shared) -> Element {
    let n_tools = tools().len();
    let n_chapters = {
        let mut n = 0;
        let mut last = "";
        for t in tools().iter() {
            if t.chapter != last {
                last = t.chapter;
                n += 1;
            }
        }
        n
    };
    let tool_sig = shared.core().tool.clone();
    let sh_nav = shared.clone();
    let nav = Element::switcher(tool_sig, move |sel| build_nav_list(sh_nav.clone(), sel))
        .width_match();
    let sh_home = shared.clone();
    let header = Element::col()
        .width_match()
        .padding_edges(Insets::new(14, 16, 12, 10))
        .spacing(4)
        .child(
            Element::row()
                .cross(Align::Center)
                .spacing(8)
                .child(
                    Element::label("知识模块")
                        .font_size(11.0)
                        .font_weight(700)
                        .fg(Color::hex(0x8FB3CC)),
                )
                .child(
                    Element::label(format!("{} 章 · {} 个工具", n_chapters, n_tools))
                        .font_size(10.5)
                        .fg(color(C_SIDEBAR_MUTED)),
                ),
        )
        .child(
            Element::row()
                .width_match()
                .clickable()
                .padding_xy(0, 4)
                .child(
                    Element::label("岗位职责 ↔ 章节方法映射见 docs/ 与每页标签")
                        .font_size(10.5)
                        .fg(color(C_SIDEBAR_MUTED))
                        .max_lines(2),
                )
                .on_click(move |ctx| {
                    sh_home.core().about_open.set(true);
                    ctx.mark_layout_dirty();
                    ctx.mark_dirty_all();
                }),
        );

    Element::col()
        .width(222)
        .height_match()
        .bg(color(C_SIDEBAR))
        .child(header)
        .child(Element::scroll().width_match().weight(1.0).child(nav))
}

// ------------------------------------------------------------------ //
//  计算器页
// ------------------------------------------------------------------ //

fn card(body: Element) -> Element {
    Element::col()
        .width_match()
        .bg(color(C_CARD))
        .corner(14.0)
        .border(color(C_BORDER), 1)
        .padding(16)
        .spacing(10)
        .child(body)
}

fn card_title(title: &str, hint: &str) -> Element {
    Element::row()
        .width_match()
        .cross(Align::Center)
        .spacing(8)
        .child(Element::leaf().size(4, 15).corner(2.0).bg(color(C_ACCENT)))
        .child(Element::label(title).font_size(13.5).font_weight(700).fg(color(C_TEXT)))
        .child(Element::flex_spacer())
        .child(Element::label(hint).font_size(10.5).fg(color(C_FAINT)).max_lines(1))
}

fn field_cell(idx: usize, f: &'static FieldSpec, shared: &Shared) -> Element {
    let sig = shared.core().inputs[idx][tools()[idx].fields.iter().position(|x| x.key == f.key).unwrap()].clone();
    let sh_commit = shared.clone();
    let input = Element::text_input(sig, f.default)
        .width_match()
        .height(32)
        .corner(8.0)
        .on_submit(move |ctx| {
            // Enter 直接计算
            compute_tool(&sh_commit, idx);
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });
    Element::col()
        .width(157)
        .spacing(4)
        .child(
            Element::row()
                .width_match()
                .cross(Align::Center)
                .spacing(4)
                .child(
                    Element::label(f.label)
                        .font_size(11.5)
                        .font_weight(600)
                        .fg(color(C_SUB))
                        .max_lines(1)
                        .weight(1.0),
                )
                .child(
                    Element::label(f.unit)
                        .font_size(10.0)
                        .fg(color(C_FAINT))
                        .max_lines(1),
                ),
        )
        .child(input)
}

fn fields_grid(shared: Shared, idx: usize) -> Element {
    let fields = tools()[idx].fields;
    let mut rows: Vec<Element> = Vec::new();
    let mut i = 0;
    while i < fields.len() {
        let mut row = Element::row().width_match().spacing(10).cross(Align::End);
        row = row.child(field_cell(idx, &fields[i], &shared));
        if i + 1 < fields.len() {
            row = row.child(field_cell(idx, &fields[i + 1], &shared));
        }
        rows.push(row);
        i += 2;
    }
    Element::col().width_match().spacing(10).children(rows)
}

fn example_chip(shared: Shared, idx: usize, ex_i: usize, ex: &'static ExamplePreset) -> Element {
    let sh = shared.clone();
    Element::button(ex.title)
        .small()
        .neutral()
        .outline_soft()
        .corner(8.0)
        .tooltip(format!("{} · {}", ex.source, ex.expect))
        .on_click(move |ctx| {
            apply_example(&sh, idx, ex_i);
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        })
}

fn build_result_body(shared: Shared, idx: usize) -> Element {
    let out: CalcOut = shared.core().results[idx].get();
    if !out.ok {
        let msg = out.tip.unwrap_or_else(|| "计算失败".to_string());
        return Element::col()
            .width_match()
            .bg(color(C_ERR_SOFT))
            .corner(10.0)
            .padding(12)
            .spacing(4)
            .child(
                Element::label("无法完成计算")
                    .font_size(12.5)
                    .font_weight(700)
                    .fg(color(C_ERR)),
            )
            .child(Element::label(msg).font_size(12.0).fg(color(C_ERR)).max_lines(4));
    }
    // 主结果块
    let mut hero = Element::col()
        .width_match()
        .bg(Color::hex(0xEFF8F9))
        .corner(10.0)
        .padding(12)
        .spacing(2)
        .child(
            Element::label(out.main_label)
                .font_size(11.5)
                .fg(color(C_ACCENT_DARK))
                .max_lines(1),
        );
    let mut big_row = Element::row().width_match().cross(Align::End).spacing(6);
    big_row = big_row.child(
        Element::label(out.main_value)
            .font_size(24.0)
            .font_weight(700)
            .fg(color(C_ACCENT_DARK))
            .max_lines(1),
    );
    if !out.main_unit.is_empty() {
        big_row = big_row.child(
            Element::label(out.main_unit)
                .font_size(12.0)
                .font_weight(600)
                .fg(color(C_MUTED))
                .padding_edges(Insets::new(0, 0, 3, 0)),
        );
    }
    hero = hero.child(big_row);

    let mut body = Element::col().width_match().spacing(6).child(hero);
    if !out.rows.is_empty() {
        let mut list: Vec<Element> = Vec::new();
        for (k, r) in out.rows.iter().enumerate() {
            let Row { label, value, unit, note } = r;
            let mut item = Element::row()
                .width_match()
                .cross(Align::Center)
                .spacing(6)
                .padding_xy(4, 5)
                .child(
                    Element::label(label.clone())
                        .font_size(11.8)
                        .fg(color(C_SUB))
                        .max_lines(2)
                        .weight(1.0),
                );
            if !note.is_empty() {
                item = item.child(
                    Element::label(note.clone())
                        .font_size(10.5)
                        .fg(color(C_FAINT))
                        .max_lines(1),
                );
            }
            item = item
                .child(
                    Element::label(value.clone())
                        .font_size(12.5)
                        .font_weight(700)
                        .fg(color(C_TEXT))
                        .max_lines(1),
                )
                .child(
                    Element::label(unit.clone())
                        .font_size(10.5)
                        .fg(color(C_MUTED))
                        .width(58)
                        .max_lines(1),
                );
            list.push(item);
            if k + 1 < out.rows.len() {
                list.push(Element::divider());
            }
        }
        body = body.child(Element::col().width_match().spacing(0).children(list));
    }
    if let Some(tip) = out.tip {
        body = body.child(
            Element::label(tip)
                .font_size(11.0)
                .fg(Color::hex(0x8A5A00))
                .bg(color(0xFFF7E8))
                .corner(8.0)
                .padding(9)
                .width_match()
                .max_lines(4),
        );
    }
    body
}

fn build_tool_page(shared: Shared, idx: usize) -> Element {
    let tool: &'static ToolSpec = &tools()[idx];

    // 标题区
    let header = Element::col()
        .width_match()
        .spacing(4)
        .child(
            Element::row()
                .width_match()
                .cross(Align::Center)
                .spacing(8)
                .child(
                    Element::label(tool.chapter)
                        .font_size(11.5)
                        .font_weight(700)
                        .fg(color(C_ACCENT)),
                )
                .child(Element::label("·").font_size(11.5).fg(color(C_FAINT)))
                .child(
                    Element::label(format!("岗位职责：{}", tool.duty))
                        .font_size(11.0)
                        .font_weight(600)
                        .fg(color(0x92400E))
                        .bg(color(C_GOLD_SOFT))
                        .corner(6.0)
                        .padding_xy(8, 2)
                        .max_lines(1),
                ),
        )
        .child(
            Element::label(tool.title)
                .font_size(21.0)
                .font_weight(700)
                .fg(color(C_TEXT))
                .max_lines(1),
        )
        .child(
            Element::label(tool.subtitle)
                .font_size(12.2)
                .fg(color(C_MUTED))
                .max_lines(2),
        );

    // 左列：输入
    let sh_calc = shared.clone();
    let calc_btn = Element::button("计算")
        .font_size(13.0)
        .font_weight(700)
        .corner(9.0)
        .height(36)
        .weight(1.0)
        .on_click(move |ctx| {
            compute_tool(&sh_calc, idx);
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });
    let sh_reset = shared.clone();
    let reset_btn = Element::button("重置")
        .small()
        .neutral()
        .outline_soft()
        .corner(9.0)
        .height(36)
        .width(76)
        .on_click(move |ctx| {
            reset_tool(&sh_reset, idx);
            ctx.mark_layout_dirty();
            ctx.mark_dirty_all();
        });

    let mut left_body = Element::col()
        .width_match()
        .spacing(10)
        .child(card_title("输入参数", "Enter 可直接计算"))
        .child(fields_grid(shared.clone(), idx))
        .child(
            Element::row()
                .width_match()
                .spacing(8)
                .cross(Align::Center)
                .child(calc_btn)
                .child(reset_btn),
        );

    if !tool.examples.is_empty() {
        let mut chips: Vec<Element> = Vec::new();
        for (ei, ex) in tool.examples.iter().enumerate() {
            chips.push(example_chip(shared.clone(), idx, ei, ex));
        }
        let note_sig = shared.core().example_note[idx].clone();
        left_body = left_body
            .child(Element::divider())
            .child(
                Element::label("教材范例（点击填入参数并自动计算）")
                    .font_size(11.0)
                    .font_weight(700)
                    .fg(color(C_MUTED)),
            )
            .child(Element::col().width_match().spacing(6).children(chips))
            .child(
                Element::label_signal(note_sig)
                    .font_size(11.0)
                    .fg(color(C_ACCENT_DARK))
                    .max_lines(3),
            );
    }

    let left = Element::col().width(344).child(card(left_body));

    // 右列：结果 + 公式
    let result_sig = shared.core().results[idx].clone();
    let sh_res = shared.clone();
    let ver_sig = shared.core().result_ver.clone();
    let result_body = Element::switcher(ver_sig, move |_| build_result_body(sh_res.clone(), idx))
        .width_match();
    let result_card = Element::col()
        .width_match()
        .bg(color(C_CARD))
        .corner(14.0)
        .border(color(C_BORDER), 1)
        .padding(16)
        .spacing(10)
        .child(card_title("计算结果", "实时对照教材算例"))
        .child(result_body);
    let _ = result_sig;

    let mut formula_children: Vec<Element> = vec![card_title("核心公式与适用说明", "")];
    for (fi, f) in tool.formulas.iter().enumerate() {
        // 公式由 LaTeX（xelatex + dvisvgm）排版为透明底 SVG，按 DPI 矢量光栅化；
        // 找不到资源时回退显示 LaTeX 源码文本（便于开发期排查）。
        let body = match crate::tools::formula_assets::formula_svg(tool.id, fi) {
            Some(svg) => Element::image_svg(svg, None),
            None => Element::label(*f)
                .font_size(12.0)
                .fg(color(0x123B52))
                .max_lines(3),
        };
        formula_children.push(
            Element::col()
                .width_match()
                .bg(Color::hex(0xF1F7FA))
                .corner(8.0)
                .padding_xy(12, 8)
                .child(body),
        );
    }
    formula_children.push(
        Element::label(tool.notes)
            .font_size(11.6)
            .fg(color(C_MUTED))
            .line_height(1.5)
            .width_match()
            .max_lines(8),
    );
    let formula_card = Element::col()
        .width_match()
        .bg(color(C_CARD))
        .corner(14.0)
        .border(color(C_BORDER), 1)
        .padding(16)
        .spacing(9)
        .children(formula_children);

    let right = Element::col().weight(1.0).spacing(12).child(result_card).child(formula_card);

    let body = Element::row()
        .width_match()
        .cross(Align::Start)
        .spacing(14)
        .child(left)
        .child(right);

    Element::scroll()
        .fill()
        .child(
            Element::col()
                .width_match()
                .padding(18)
                .spacing(12)
                .child(header)
                .child(body),
        )
}

// ------------------------------------------------------------------ //
//  状态栏（自绘：呼吸灯 30 FPS 节拍 + 内存 / 缩放 / 实测帧率，文字每秒刷新）
// ------------------------------------------------------------------ //

pub struct StatusBar {
    pub shared: Shared,
}

fn elide(canvas: &mut dyn Canvas, text: &str, ts: &TextStyle, max_w: f32) -> String {
    if max_w <= 4.0 {
        return String::new();
    }
    if canvas.text_advance(text, ts) <= max_w {
        return text.to_string();
    }
    let ell = "…";
    let ell_w = canvas.text_advance(ell, ts);
    let mut out = String::new();
    let mut w = 0.0f32;
    for ch in text.chars() {
        let mut tmp = [0u8; 4];
        let s = ch.encode_utf8(&mut tmp);
        let cw = canvas.text_advance(s, ts);
        if w + cw + ell_w > max_w {
            break;
        }
        out.push(ch);
        w += cw;
    }
    out.push('…');
    out
}

impl Widget for StatusBar {
    fn measure(&self, avail: Size, _style: &Style, _text: &mut dyn TextEngine) -> Size {
        Size::new(avail.w.max(400), 34)
    }

    fn paint(
        &self,
        bounds: Rect,
        _content: Rect,
        _focused: bool,
        _enabled: bool,
        canvas: &mut dyn Canvas,
        _style: &Style,
    ) {
        // 统计 1 s 窗口内的重绘帧数，窗口结束时一次性更新显示的 FPS（每秒只变一次，不晃眼）
        let now = Instant::now();
        {
            let c = self.shared.core();
            c.status_rect.set(bounds);
            match c.fps_window_start.get() {
                None => {
                    c.fps_window_start.set(Some(now));
                    c.fps_frames.set(0);
                }
                Some(t0) => {
                    let elapsed = now.duration_since(t0).as_secs_f32();
                    if elapsed >= STATUS_TEXT_SECS {
                        let frames = c.fps_frames.get() + 1;
                        let fps = frames as f32 / elapsed;
                        c.fps.set(fps);
                        c.fps_window_start.set(Some(now));
                        c.fps_frames.set(0);
                    } else {
                        c.fps_frames.set(c.fps_frames.get() + 1);
                    }
                }
            }
        }

        let x = bounds.x as f32;
        let y = bounds.y as f32;
        let w = bounds.w as f32;
        let h = bounds.h as f32;
        // 顶部分隔线 + 白底
        canvas.fill_rect(x, y, w, h, &pf(C_TITLE));
        canvas.fill_rect(x, y, w, 1.0, &pf(C_BORDER));

        // 呼吸灯：相位 1.2s，半径/透明度随相位变化（30 FPS 节拍由下方 request_repaint_in_after 调度）
        let phase = (clock_ms() % 1200) as f32 / 1200.0;
        let wave = 0.5 - 0.5 * (phase * std::f32::consts::TAU).cos(); // 0..1
        let cy = y + h / 2.0;
        let alpha = (90.0 + 150.0 * wave) as u8;
        canvas.fill_circle(
            x + 18.0,
            cy,
            2.6 + 1.1 * wave,
            &Paint::fill(Color::rgba(14, 116, 144, alpha)),
        );
        canvas.fill_circle(x + 18.0, cy, 1.6, &pf(C_ACCENT));

        let ts_right = TextStyle::new(11.0).with_weight(500);
        let ts_left = TextStyle::new(11.2).with_weight(600);

        let (scale, mem, fps, msg) = {
            let c = self.shared.core();
            let msg = c.msg.borrow().clone();
            (c.ui_scale, c.mem_mb.get(), c.fps.get(), msg)
        };
        let right_text = format!(
            "缩放 {:.0}%  ·  内存 {:.1} MB  ·  刷新 {:.1} FPS（30 节拍 · 每秒刷新）  ·  windui {}",
            scale * 100.0,
            mem,
            fps,
            windui::VERSION
        );
        let right_w = canvas.text_advance(&right_text, &ts_right) as i32;
        let right_x = bounds.right() - 14 - right_w;
        canvas.draw_text(
            &right_text,
            Rect::new(right_x, bounds.y, right_w + 4, bounds.h),
            color(C_MUTED),
            Align::Start,
            &ts_right,
        );

        let left_text = if msg.trim().is_empty() {
            format!(
                "就绪 · {} 个计算工具 · 教材《油藏工程原理》第三版",
                tools().len()
            )
        } else {
            msg
        };
        let left_x = bounds.x + 30;
        let max_w = (right_x - 12 - left_x).max(10) as f32;
        let shown = elide(canvas, &left_text, &ts_left, max_w);
        canvas.draw_text(
            &shown,
            Rect::new(left_x, bounds.y, max_w as i32, bounds.h),
            color(C_SUB),
            Align::Start,
            &ts_left,
        );

        // 仅重绘状态栏这一小块；32 ms 后唤醒下一帧（≈30 FPS，稳定不抖动）
        windui::anim::request_repaint_in_after(bounds, REFRESH_MS);
    }
}

// ------------------------------------------------------------------ //
//  关于 / 使用说明
// ------------------------------------------------------------------ //

fn info_line(title: &str, body: &str) -> Element {
    Element::row()
        .width_match()
        .cross(Align::Start)
        .spacing(8)
        .child(
            Element::label(title)
                .font_size(12.0)
                .font_weight(700)
                .fg(color(C_TEXT))
                .width(84),
        )
        .child(
            Element::label(body)
                .font_size(11.8)
                .fg(color(C_SUB))
                .weight(1.0)
                .line_height(1.45),
        )
}

pub fn build_about(shared: Shared) -> Element {
    let open = shared.core().about_open.clone();
    let sh1 = shared.clone();
    let sh2 = shared.clone();
    let sh_close = shared.clone();
    let panel = Element::col()
        .width(680)
        .bg(color(C_CARD))
        .corner(16.0)
        .border(color(C_BORDER), 1)
        .padding(22)
        .spacing(9)
        .child(
            Element::row()
                .width_match()
                .cross(Align::Center)
                .spacing(10)
                .child(
                    Element::image_bytes(include_bytes!("../assets/app-icon-64.png"))
                        .width(38)
                        .height(38),
                )
                .child(
                    Element::col()
                        .weight(1.0)
                        .child(
                            Element::label("ReservoirKit · 油藏工程计算器")
                                .font_size(17.0)
                                .font_weight(700)
                                .fg(color(C_TEXT)),
                        )
                        .child(
                            Element::label(format!(
                                "《油藏工程原理》（第三版，李传亮）方法库 · {} 个计算工具 · Rust + windui {}",
                                tools().len(),
                                windui::VERSION
                            ))
                            .font_size(11.5)
                            .fg(color(C_MUTED)),
                        ),
                )
                .child(
                    Element::icon_button("×".to_string())
                        .size(28, 28)
                        .fg(color(C_MUTED))
                        .on_click(move |ctx| {
                            sh2.core().about_open.set(false);
                            ctx.mark_layout_dirty();
                            ctx.mark_dirty_all();
                        }),
                ),
        )
        .child(Element::divider())
        .child(info_line(
            "覆盖范围",
            "第 1–12 章与附录 A：储量与地质特征、油气藏流体、岩石物性、压力与温度、气藏/油藏物质平衡、油井/气井试井、产量递减、含水上升、底水油藏、油藏工程设计、线性回归。每页列出核心公式、适用条件与教材例题/习题预设。",
        ))
        .child(info_line(
            "操作",
            "左侧选择工具；输入参数后按「计算」或 Enter；点「教材范例」按钮自动填入例题参数并计算，结果下方给出教材答案对照。",
        ))
        .child(info_line(
            "快捷键",
            "Ctrl + = / Ctrl + - 逐档缩放界面 · Ctrl + 0 恢复自动缩放 · Ctrl + F1 或 F1 打开本说明 · Esc 关闭弹窗。",
        ))
        .child(info_line(
            "缩放与内存",
            "自动缩放按屏幕 DPI 自适应（高分屏封顶 125%）；手动档位 90% – 200%，最高 200%（帧缓冲随物理像素面积增长，大比例或最大化时内存会超过 10 MB，还原即回落）。启动不聚焦输入框以避开中文输入法 TSF 常驻开销。状态栏显示进程私有内存（PagefileUsage）与实测刷新帧率，文字每秒才刷新一次，避免数字跳动晃眼。",
        ))
        .child(info_line(
            "刷新帧率",
            "界面动画（状态栏呼吸灯）由自绘控件以 32 ms 节拍精确调度、只局部重绘状态栏，实测约 30 FPS，稳定不抖动；内存与帧率文字每秒更新一次。无动画时宿主阻塞空闲，不做空转。",
        ))
        .child(info_line(
            "单实例与图标",
            "同一登录会话只允许运行一个实例：重复启动会把参数转发给首实例并唤起已有窗口；exe、任务栏与窗口图标均为内置油滴地层图标。",
        ))
        .child(info_line(
            "参考实现",
            "Python 参考脚本位于项目 methods/（每章一个模块，内置教材算例）；LaTeX 详解位于 docs/latex/，可编译为 PDF。",
        ))
        .child(
            Element::row()
                .width_match()
                .padding_edges(Insets::new(0, 4, 0, 0))
                .child(Element::flex_spacer())
                .child(
                    Element::button("知道了")
                        .corner(8.0)
                        .on_click(move |ctx| {
                            sh_close.core().about_open.set(false);
                            ctx.mark_layout_dirty();
                            ctx.mark_dirty_all();
                        }),
                ),
        );
    Element::dialog(open, panel)
}

// ------------------------------------------------------------------ //
//  根布局
// ------------------------------------------------------------------ //

pub fn build_root(shared: Shared) -> Element {
    let tool_sig = shared.core().tool.clone();
    let sh_page = shared.clone();
    let page = Element::switcher(tool_sig, move |idx| build_tool_page(sh_page.clone(), idx))
        .weight(1.0)
        .width_match();

    let main_col = Element::col().fill().child(
        Element::col()
            .fill()
            .bg(color(C_BG))
            .child(build_title_bar(shared.clone()))
            .child(
                Element::row()
                    .width_match()
                    .weight(1.0)
                    .cross(Align::Stretch)
                    .child(build_sidebar(shared.clone()))
                    .child(page),
            )
            .child(
                Element::row()
                    .width_match()
                    .padding_edges(Insets::new(0, 0, 0, 0))
                    .child(
                        Element::leaf()
                            .widget(StatusBar { shared: shared.clone() })
                            .width_match()
                            .height(34),
                    ),
            ),
    );
    Element::stack()
        .fill()
        .bg(color(C_BG))
        .child(main_col)
        .child(build_about(shared))
}

// 让 `use` 中的 EventCtx / ShortcutCtx / KeyEvent 在快捷键接入时保持可用
#[allow(dead_code)]
pub fn handle_shortcut(
    ctx: &mut ShortcutCtx,
    ev: &KeyEvent,
    shared: &Shared,
) -> bool {
    if !ev.pressed {
        return false;
    }
    if ev.ctrl {
        match ev.key {
            Key::Char('=') | Key::Char('+') | Key::Other(0xBB) | Key::NumpadAdd => {
                shared.core_mut().step_ui_scale(1);
                shared.poke();
                return true;
            }
            Key::Char('-') | Key::Other(0xBD) | Key::NumpadSubtract => {
                shared.core_mut().step_ui_scale(-1);
                shared.poke();
                return true;
            }
            Key::Char('0') | Key::Other(0x30) => {
                shared.core_mut().apply_ui_scale(None);
                shared.poke();
                return true;
            }
            Key::F(1) => {
                shared.core().about_open.set(true);
                shared.poke();
                return true;
            }
            _ => {}
        }
    }
    if ev.key == Key::F(1) {
        shared.core().about_open.set(true);
        shared.poke();
        return true;
    }
    if ev.key == Key::Escape && shared.core().about_open.get() {
        shared.core().about_open.set(false);
        shared.poke();
        return true;
    }
    // 左右方向键切换工具（不在输入框内时）
    if !ctx.focus_accepts_text() {
        match ev.key {
            Key::Up | Key::Left => {
                let cur = shared.core().cur_tool();
                if cur > 0 {
                    shared.core_mut().select_tool(cur - 1);
                    shared.poke();
                    return true;
                }
            }
            Key::Down | Key::Right => {
                let cur = shared.core().cur_tool();
                if cur + 1 < tools().len() {
                    shared.core_mut().select_tool(cur + 1);
                    shared.poke();
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// 每秒回调一次：刷新状态栏里的内存读数；帧率显示由状态栏在 1 s 采样窗口结束时更新。
pub fn make_interval(shared: Shared) -> impl FnMut(&mut EventCtx) {
    move |ctx: &mut EventCtx| {
        let now_mem = crate::sys::private_mb();
        let rect = {
            let c = shared.core();
            if now_mem > 0.0 {
                c.mem_mb.set(now_mem);
            }
            c.status_rect.get()
        };
        if rect.w > 0 {
            ctx.mark_dirty_rect(rect);
        }
    }
}

pub fn make_ticker(shared: Shared) -> impl FnMut(&mut EventCtx) {
    let _ = shared;
    move |_ctx: &mut EventCtx| {}
}

pub const _REFRESH_INTERVAL: Duration = Duration::from_millis(REFRESH_MS);


