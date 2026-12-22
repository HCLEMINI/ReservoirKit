//! 第 11 章 底水油藏 计算器：Dupuit 临界产量、不渗透隔板临界产量与增产倍数、带隔板底水油井见水时间。

use crate::calc::ch11 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第11章 底水油藏";

fn run_dupuit(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 9)?;
    let v = nums(raw, &["渗透率 k", "油层厚度 h_o", "射开厚度 h_p", "水密度 ρ_w", "油密度 ρ_o", "原油黏度 μ_o", "供给半径 r_e", "井筒半径 r_w", "表皮因子 s"])?;
    let d = c::dupuit_critical_rate(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8])?;
    let rows = vec![
        Row::new("密度差 Δρ = ρ_w − ρ_o", fmt_num(d.delta_rho), "t/m³"),
        Row::new("打开程度 b = h_p/h_o", fmt_num(d.b), "无量纲"),
        Row::new("分母 ln(re/rw) + s", fmt_num((v[6] / v[7]).ln() + v[8]), "无量纲"),
        Row::new("临界产量 q_c", fmt_num(d.q_c), "m³/d").note("Dupuit 公式"),
        Row::new("按 330 d/a 折算年产量", fmt_num(d.q_c * 330.0), "m³/a"),
        Row::new("超过临界产量的后果", "底水锥进，含水上升、见水提前".to_string(), ""),
    ];
    Ok(CalcOut::ok("Dupuit 临界产量 q_c", fmt_num(d.q_c), "m³/d", rows).with_tip(
        "底水油藏油井产量必须控制在临界产量 q_c 以下，才能避免底水锥进（水锥稳定条件）。q_c 随 k、Δρ、h_o²−h_p²（射开越少越大）增大，随 μ_o、ln(re/rw)+s 增大而减小；实际生产常按 q_c 的 1/3~2/3 配产。单位：k μm²、ρ t/m³、μ mPa·s、q m³/d。",
    ))
}

fn run_baffle(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 10)?;
    let v = nums(raw, &["渗透率 k", "油层厚度 h_o", "隔板高度 h_b", "水密度 ρ_w", "油密度 ρ_o", "原油黏度 μ_o", "供给半径 r_e", "隔板半径 r_b", "井筒半径 r_w", "表皮因子 s"])?;
    let b = c::baffle_critical_rate(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9])?;

    let rows = vec![
        Row::new("隔板相对高度 b = h_b/h_o", fmt_num(b.b), "无量纲"),
        Row::new("不渗透隔板临界产量 q_cb", fmt_num(b.q_cb), "m³/d").note("πkΔρg(2h_o·h_b−h_b²)/[μ_o·ln(re/r_b)]×0.0864"),
        Row::new("临界产量增大倍数", fmt_num(b.ratio), "倍").note("[ln(re/rw)+s]/ln(re/r_b)"),
        Row::new("隔板半径 r_b 越大", "ln(re/r_b) 越小 → q_cb 越大".to_string(), ""),

    ];
    Ok(CalcOut::ok("隔板临界产量 q_cb", fmt_num(b.q_cb), "m³/d", rows).with_tip(
        "李传亮隔板理论：底水与油层之间存在不渗透隔板（夹层）时，底水只能绕过隔板边缘锥进，临界产量显著提高（可达数倍至数十倍）；隔板半径越大、隔板越高，效果越好。这正是“避射隔板、控制射孔段”开发策略的理论依据。",
    ))
}

fn run_breakthrough(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 10)?;
    let v = nums(raw, &["油层厚度 h_o", "射开厚度 h_p", "隔板高度 h_b", "孔隙度 φ", "水相黏度 μ_w", "油相黏度 μ_o", "垂向渗透率系数 α", "地下产油量 q_o", "供给半径 r_e", "隔板半径 r_b"])?;
    let t = c::breakthrough_baffle(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9])?;
    let b = v[1] / v[0];
    let mu_r = v[4] / v[5];
    let term_baffle = v[2] * v[2] / (v[8] / v[9]).ln();
    let term_radial = (1.0 - b) * v[6] * v[9] * v[9] / mu_r;
    let rows = vec![
        Row::new("打开程度 b = h_p/h_o", fmt_num(b), "无量纲"),
        Row::new("黏度比 μ_R = μ_w/μ_o", fmt_num(mu_r), "无量纲"),
        Row::new("隔板项 h_b²/ln(re/r_b)", fmt_num(term_baffle), "m²"),
        Row::new("径向绕流项 (1−b)·α·r_b²/μ_R", fmt_num(term_radial), "m²"),
        Row::new("见水时间 t_bt", fmt_num(t), "d"),
        Row::new("见水时间 t_bt", fmt_num(t / 365.0), "a"),
    ];
    Ok(CalcOut::ok("见水时间 t_bt", fmt_num(t), "d", rows).with_tip(
        "带隔板底水油井见水时间简化式（第 11 章 11.4 节）：假设底水绕隔板边缘沿径向流入井底。q_o 为地下体积产量（m³/d），若给地面产量需乘 B_o；α 为垂向渗透率系数（k_v/k_h）。隔板项远大于径向项时，见水时间主要取决于隔板尺寸。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "dupuit-critical",
            chapter: CH,
            title: "底水油井 Dupuit 临界产量",
            subtitle: "由渗透率、油层厚度、射开厚度、油水密度差与黏度计算无隔板底水油井的临界产量（水锥稳定极限）。",
            duty: "开发方案 · 动态分析 · 合理配产",
            formulas: &[
                r#"q_c = \frac{0.0864\,\pi\,k\,(\rho_w - \rho_o)\,g\,(h_o^2 - h_p^2)}{\mu_o\left[\ln(r_e/r_w) + s\right]}"#,
                r#"b = \frac{h_p}{h_o}\ \text{（打开程度）} \qquad q_c \propto (1 - b^2)\,h_o^2"#,
            ],
            notes: "单位：k μm²、h m、ρ t/m³（或 g/cm³）、μ mPa·s、q m³/d、g=9.81。产量超过 q_c 底水即锥进；实际配产一般取临界产量的 1/3~2/3。射开程度 b 越小（避射下部油层）q_c 越高。",
            fields: &[
                FieldSpec { key: "k", label: "渗透率 k", unit: "μm²", default: "0.2" },
                FieldSpec { key: "ho", label: "油层厚度 h_o", unit: "m", default: "17" },
                FieldSpec { key: "hp", label: "射开厚度 h_p", unit: "m", default: "12" },
                FieldSpec { key: "rhow", label: "水密度 ρ_w", unit: "t/m³", default: "1.01" },
                FieldSpec { key: "rhoo", label: "油密度 ρ_o", unit: "t/m³", default: "0.6591" },
                FieldSpec { key: "mu", label: "原油黏度 μ_o", unit: "mPa·s", default: "0.3" },
                FieldSpec { key: "re", label: "供给半径 r_e", unit: "m", default: "500" },
                FieldSpec { key: "rw", label: "井筒半径 r_w", unit: "m", default: "0.1" },
                FieldSpec { key: "s", label: "表皮因子 s", unit: "无量纲", default: "3" },
            ],
            examples: &[ExamplePreset {
                title: "第六节 SC1 井算例 · Dupuit 临界产量",
                source: "SC1井算例",
                expect: "教材答案：SC1 井按 2/3 经验法则射开 12 m 时 q_c=7.843 m³/d",
                pairs: &[("k", "0.2"), ("ho", "17"), ("hp", "12"), ("rhow", "1.01"), ("rhoo", "0.6591"), ("mu", "0.3"), ("re", "500"), ("rw", "0.1"), ("s", "3")],
            }],
            run: run_dupuit,
        },
        ToolSpec {
            id: "baffle-critical",
            chapter: CH,
            title: "不渗透隔板临界产量与增产倍数",
            subtitle: "底水与油层间存在不渗透隔板时，计算隔板临界产量 q_cb 及相对无隔板时的临界产量增大倍数。",
            duty: "开发方案 · 动态分析 · 底水油藏射孔优化",
            formulas: &[
                r#"q_{cb} = \frac{0.0864\,\pi\,k\,(\rho_w - \rho_o)\,g\,(2 h_o h_b - h_b^2)}{\mu_o\,\ln(r_e/r_b)}"#,
                r#"\text{增产倍数} = \frac{\ln(r_e/r_w) + s}{\ln(r_e/r_b)}"#,
            ],
            notes: "李传亮隔板理论。h_b 为隔板距油水界面的高度（隔板位于油层底部之上），r_b 为隔板半径。r_b 越接近 r_e、h_b 越大，q_cb 越高。当 r_b→r_e 时分母趋 0，公式不再适用（隔板完全封隔底水）。",
            fields: &[
                FieldSpec { key: "k", label: "渗透率 k", unit: "μm²", default: "0.2" },
                FieldSpec { key: "ho", label: "油层厚度 h_o", unit: "m", default: "17" },
                FieldSpec { key: "hb", label: "隔板高度 h_b", unit: "m", default: "10" },
                FieldSpec { key: "rhow", label: "水密度 ρ_w", unit: "t/m³", default: "1.01" },
                FieldSpec { key: "rhoo", label: "油密度 ρ_o", unit: "t/m³", default: "0.6591" },
                FieldSpec { key: "mu", label: "原油黏度 μ_o", unit: "mPa·s", default: "0.3" },
                FieldSpec { key: "re", label: "供给半径 r_e", unit: "m", default: "500" },
                FieldSpec { key: "rb", label: "隔板半径 r_b", unit: "m", default: "300" },
                FieldSpec { key: "rw", label: "井筒半径 r_w", unit: "m", default: "0.1" },
                FieldSpec { key: "s", label: "表皮因子 s", unit: "无量纲", default: "3" },
            ],
            examples: &[ExamplePreset {
                title: "第六节 SC1 井算例 · 1 号隔板（h_b=10 m，r_b=300 m）",
                source: "SC1井算例",
                expect: "教材答案：SC1 井 1 号隔板 q_cb=292.66 m³/d（2 号隔板 h_b=7 m 时 230.47 m³/d），较无隔板 7.84 m³/d 提高数十倍",
                pairs: &[("k", "0.2"), ("ho", "17"), ("hb", "10"), ("rhow", "1.01"), ("rhoo", "0.6591"), ("mu", "0.3"), ("re", "500"), ("rb", "300"), ("rw", "0.1"), ("s", "3")],
            }],
            run: run_baffle,
        },
        ToolSpec {
            id: "baffle-breakthrough",
            chapter: CH,
            title: "带隔板底水油井见水时间（简化式）",
            subtitle: "给定油层、隔板、流体参数与地下产量，计算底水绕过不渗透隔板到达井底的见水时间。",
            duty: "开发方案 · 动态分析 · 见水时间预测",
            formulas: &[
                r#"t_{bt} = \frac{2\pi h_o \mu_R \varphi}{\alpha\,q_o}\left[\frac{h_b^2}{\ln(r_e/r_b)} + \frac{(1-b)\,\alpha\,r_b^2}{\mu_R}\right]"#,
                r#"\mu_R = \frac{\mu_w}{\mu_o} \qquad b = \frac{h_p}{h_o}"#,
            ],
            notes: "简化式（第 11 章 11.4 节）：底水绕过隔板边缘沿径向流向井底。q_o 为地下体积产油量 m³/d（地面产量×B_o）；α 为垂向渗透率系数 k_v/k_h；t_bt 单位 d。若 r_b 很小或 h_b→0，退化为无隔板见水时间。",
            fields: &[
                FieldSpec { key: "ho", label: "油层厚度 h_o", unit: "m", default: "25" },
                FieldSpec { key: "hp", label: "射开厚度 h_p", unit: "m", default: "15" },
                FieldSpec { key: "hb", label: "隔板高度 h_b", unit: "m", default: "10" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.25" },
                FieldSpec { key: "muw", label: "水相黏度 μ_w", unit: "mPa·s", default: "0.5" },
                FieldSpec { key: "muo", label: "油相黏度 μ_o", unit: "mPa·s", default: "1" },
                FieldSpec { key: "alpha", label: "垂向渗透率系数 α", unit: "k_v/k_h", default: "0.5" },
                FieldSpec { key: "qo", label: "地下产油量 q_o", unit: "m³/d", default: "240" },
                FieldSpec { key: "re", label: "供给半径 r_e", unit: "m", default: "500" },
                FieldSpec { key: "rb", label: "隔板半径 r_b", unit: "m", default: "250" },
            ],
            examples: &[ExamplePreset {
                title: "习题11-1 · 带隔板油井见水时间",
                source: "习题11-1",
                expect: "教材答案：地面 200 m³/d（B_o=1.2 → 地下 240 m³/d）生产时见水时间 t_bt=4114.2 d（约 11.3 a）",
                pairs: &[("ho", "25"), ("hp", "15"), ("hb", "10"), ("phi", "0.25"), ("muw", "0.5"), ("muo", "1"), ("alpha", "0.5"), ("qo", "240"), ("re", "500"), ("rb", "250")],
            }],
            run: run_breakthrough,
        },
    ]
}
