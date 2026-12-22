//! 第 10 章 水驱油藏 计算器：Buckley-Leverett 分流率与 Welge 前缘、甲型水驱曲线分析。

use crate::calc::ch10 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第10章 水驱油藏";

fn run_welge(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 7)?;
    let sw = list(&raw[0], "含水饱和度节点 Sw")?;
    let kro = list(&raw[1], "油相相对渗透率 k_ro")?;
    let krw = list(&raw[2], "水相相对渗透率 k_rw")?;
    let v = nums(&raw[3..7], &["油相黏度 μ_o", "水相黏度 μ_w", "束缚水饱和度 Swc", "残余油饱和度 Sor"])?;
    let fw = c::fractional_flow_curve(&sw, &kro, &krw, v[0], v[1])?;
    let w = c::welge_front(&sw, &fw, v[2])?;
    let ed = c::displacement_efficiency(v[2], v[3])?;
    let last = fw.len() - 1;
    let rows = vec![
        Row::new("流度比 μ_R = μ_w/μ_o", fmt_num(v[1] / v[0]), "无量纲"),
        Row::new("终点（最大 Sw）分流率 f_w", fmt_num(fw[last] * 100.0), "%"),
        Row::new("前缘含水饱和度 S_wf", fmt_num(w.swf), "小数").note("过 (Swc,0) 作 f_w 曲线切线之切点"),
        Row::new("前缘分流率 f_w(S_wf)", fmt_num(w.fwf), "小数"),
        Row::new("前缘切线斜率 f'_w(S_wf)", fmt_num(w.fw_prime), "无量纲").note("= 1/t_D,bt"),
        Row::new("见水时无因次时间 t_D,bt", fmt_num(w.t_d_bt), "PV").note("1/f'_w(S_wf)"),
        Row::new("见水时平均含水饱和度 S̄_w", fmt_num(w.s_wbar), "小数").note("Swc + t_D,bt"),
        Row::new("无水采出程度 R_o,bt", fmt_num(w.ro_bt * 100.0), "%").note("t_D,bt/(1−Swc)"),
        Row::new("驱替效率 E_d", fmt_num(ed * 100.0), "%").note("(1−Swc−Sor)/(1−Swc)"),
    ];
    Ok(CalcOut::ok("无水采出程度 R_o,bt", fmt_num(w.ro_bt * 100.0), "%", rows).with_tip(
        "Buckley–Leverett 一维水驱理论：分流率曲线上过 (Swc, 0) 的切线决定驱替前缘饱和度与见水时的无因次时间。前缘不是活塞式推进，而是高含水饱和度带逐渐追上并突破；流度比越大、黏性指进越强，见水越早。Sw、k_ro、k_rw 三列节点需一一对应。",
    ))
}

fn run_type_a(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let np = list(&raw[0], "累产油量序列 Np")?;
    let wp = list(&raw[1], "累产水量序列 Wp")?;
    let v = nums(&raw[2..5], &["地质储量 N", "极限含水率 fw_lim", "预测采出程度 Ro"])?;
    let t = c::type_a_analysis(&np, &wp, v[1])?;
    let fw_pred = c::type_a_fw(v[2], t.c, t.d)?;
    let d_n = t.b * v[0];
    let e_r_n = (((v[1] / (1.0 - v[1])).ln() - t.c) / d_n).clamp(0.0, 1.0);
    let rows = vec![
        Row::new("甲型曲线截距 a", fmt_num(t.a), "—").note("ln Wp = a + b·Np"),
        Row::new("甲型曲线斜率 b", fmt_num(t.b), "1/10⁴t"),
        Row::new("拟合相关系数 r²", fmt_num(t.r2), "无量纲"),
        Row::new("水驱控制储量 N_w = 17.25/b", fmt_num(t.n_w), "10⁴t").note("甲型曲线标定储量"),
        Row::new("常数 c = a + ln b", fmt_num(t.c), "—"),
        Row::new("系数 d = 17.25（按 N_w）", fmt_num(t.d), "—").note("f_w = 1/[1+e^(−(c+d·R_o))]"),
        Row::new("最终采收率 E_R（按 N_w）", fmt_num(t.e_r * 100.0), "%").note("极限含水率 fw_lim 对应"),
        Row::new("可采储量 N_R（按 N_w）", fmt_num(t.n_r), "10⁴t"),
        Row::new("水驱控制程度 N_w/N", fmt_num(t.n_w / v[0] * 100.0), "%"),
        Row::new("按地质储量标定 d_N = b·N", fmt_num(d_n), "—"),
        Row::new("按地质储量标定采收率 E_R,N", fmt_num(e_r_n * 100.0), "%"),
        Row::new("fw=50% 时采出程度 R_o", fmt_num(t.ro_at_fw50 * 100.0), "%"),
        Row::new("含水上升率峰值（fw=50%）", fmt_num(t.max_rise_rate), "%/1%").note("d·fw·(1−fw)，每采出 1% 储量含水上升的百分点"),
        Row::new(format!("预测 R_o={}% 时含水率 f_w", fmt_num(v[2] * 100.0)), fmt_num(fw_pred * 100.0), "%").note("1/[1+e^(−(c+d·R_o))]"),
    ];
    Ok(CalcOut::ok("水驱可采储量 N_R", fmt_num(t.n_r), "10⁴ t", rows).with_tip(
        "甲型水驱曲线 ln Wp = a + b·Np 是油田最常用的水驱动态预测工具：b 的倒数×17.25 即水驱控制储量 N_w；由 c、d 可预测不同含水率下的采出程度、采出程度对应的含水率以及含水上升率峰值（fw=50% 处为 d/4）。取直线段数据（一般含水 40%~80% 之后）。Np、Wp 单位需一致（10⁴t）。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "bl-welge",
            chapter: CH,
            title: "Buckley-Leverett 分流率与 Welge 切线法前缘",
            subtitle: "由油水相渗曲线与黏度计算分流率曲线，用 Welge 切线法求驱替前缘饱和度、见水无因次时间与无水采出程度。",
            duty: "开发方案 · 动态分析 · 注水开发指标预测",
            formulas: &[
                r#"f_w(S_w) = \frac{1}{1 + \dfrac{\mu_w}{\mu_o}\cdot\dfrac{k_{ro}}{k_{rw}}}"#,
                r#"\begin{aligned} &\text{前缘：过 }(S_{wc},0)\text{ 作 }f_w(S_w)\text{ 的切线}\ \Rightarrow\ S_{wf} \\ &f'_w(S_{wf}) = \frac{1}{t_{D,bt}} \end{aligned}"#,
                r#"\begin{aligned} &t_{D,bt} = \frac{1}{f'_w(S_{wf})} \qquad \bar{S}_w = S_{wc} + t_{D,bt} \\ &R_{o,bt} = \frac{t_{D,bt}}{1 - S_{wc}} \qquad E_d = \frac{1 - S_{wc} - S_{or}}{1 - S_{wc}} \end{aligned}"#,
            ],
            notes: "Sw 节点严格递增，且 k_rw 从 0（Sw=Swc）单调升到端点、k_ro 单调降到 0（Sor）。Sw、k_ro、k_rw 用逗号分隔一一对应。t_D 以孔隙体积 PV 计。",
            fields: &[
                FieldSpec { key: "sw", label: "Sw 节点", unit: "小数 逗号分隔", default: "0.3, 0.35, 0.43, 0.52, 0.6, 0.65, 0.7, 0.75" },
                FieldSpec { key: "kro", label: "油相相渗 k_ro", unit: "逗号分隔", default: "1.0, 0.74, 0.45, 0.25, 0.13, 0.07, 0.03, 0.0" },
                FieldSpec { key: "krw", label: "水相相渗 k_rw", unit: "逗号分隔", default: "0.0, 0.008, 0.038, 0.08, 0.13, 0.18, 0.23, 0.3" },
                FieldSpec { key: "muo", label: "油相黏度 μ_o", unit: "mPa·s", default: "10" },
                FieldSpec { key: "muw", label: "水相黏度 μ_w", unit: "mPa·s", default: "1" },
                FieldSpec { key: "swc", label: "束缚水饱和度 Swc", unit: "小数", default: "0.3" },
                FieldSpec { key: "sor", label: "残余油饱和度 Sor", unit: "小数", default: "0.25" },
            ],
            examples: &[ExamplePreset {
                title: "习题10-1 · 分流率曲线与 Welge 切线法前缘",
                source: "习题10-1",
                expect: "教材答案：前缘 Swf=0.4703、fwf=0.610、f'w=3.583；tD,bt=0.2791、S̄w=0.5791、Ro,bt=39.88%；Ed=64.29%",
                pairs: &[
                    ("sw", "0.3, 0.35, 0.43, 0.52, 0.6, 0.65, 0.7, 0.75"),
                    ("kro", "1.0, 0.74, 0.45, 0.25, 0.13, 0.07, 0.03, 0.0"),
                    ("krw", "0.0, 0.008, 0.038, 0.08, 0.13, 0.18, 0.23, 0.3"),
                    ("muo", "10"), ("muw", "1"), ("swc", "0.3"), ("sor", "0.25"),
                ],
            }],
            run: run_welge,
        },
        ToolSpec {
            id: "type-a-waterflood",
            chapter: CH,
            title: "甲型水驱曲线分析与含水预测",
            subtitle: "对累产油—累产水做 ln Wp = a + b·Np 回归，求水驱控制储量、可采储量、采收率及指定采出程度下的含水率。",
            duty: "动态分析 · 产量规划 · 采收率标定 · 储量评估",
            formulas: &[
                r#"\ln W_p = a + b\,N_p \qquad N_w = \frac{17.25}{b} \qquad c = a + \ln b \qquad d = 17.25"#,
                r#"\begin{aligned} &f_w = \frac{1}{1 + e^{-(c + d\,R_o)}} \qquad E_R = \frac{\ln\!\left(\dfrac{f_{w,\mathrm{lim}}}{1 - f_{w,\mathrm{lim}}}\right) - c}{d} \\ &N_R = N_w\,E_R \end{aligned}"#,
                r#"\text{含水上升率} = d\,f_w(1-f_w)\quad\left(f_w = 50\%\ \text{时最大，为}\ \frac{d}{4}\right)"#,
            ],
            notes: "取甲型曲线直线段（中高含水期）。Np、Wp 同单位（10⁴t），Np 为累产油、Wp 为累产水。按水驱控制储量 N_w 标定 d=17.25；若要按地质储量 N 标定，d_N = b·N（界面同时给出）。fw_lim 一般取 0.98。",
            fields: &[
                FieldSpec { key: "np", label: "累产油 Np 序列", unit: "10⁴t 逗号分隔", default: "341, 388, 420, 443, 463, 483, 500" },
                FieldSpec { key: "wp", label: "累产水 Wp 序列", unit: "10⁴t 逗号分隔", default: "413, 611, 801, 973, 1151, 1357, 1600" },
                FieldSpec { key: "n", label: "地质储量 N", unit: "10⁴t", default: "3000" },
                FieldSpec { key: "fwlim", label: "极限含水率 fw_lim", unit: "小数", default: "0.98" },
                FieldSpec { key: "ro", label: "预测采出程度 R_o", unit: "小数", default: "0.2" },
            ],
            examples: &[ExamplePreset {
                title: "习题10-15 · 甲型水驱曲线分析与预测",
                source: "习题10-15",
                expect: "教材答案：a=3.1317，b=0.008467，r²=0.9998；N_w=2037.4×10⁴t，c=−1.640，d=17.25，E_R=32.07%，N_R=653.3×10⁴t；R_o=20% 时 fw=85.94%",
                pairs: &[
                    ("np", "341, 388, 420, 443, 463, 483, 500"),
                    ("wp", "413, 611, 801, 973, 1151, 1357, 1600"),
                    ("n", "3000"), ("fwlim", "0.98"), ("ro", "0.2"),
                ],
            }],
            run: run_type_a,
        },
    ]
}