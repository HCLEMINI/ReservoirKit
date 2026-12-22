//! 第 6 章 油藏物质平衡 计算器：弹性驱动指示曲线、弹性采收率、水压驱动物质平衡与驱动指数、
//! 综合驱动物质平衡通式、Fetkovich 离散水侵。

use crate::calc::ch06 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第6章 油藏物质平衡";

fn run_indicator(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 9)?;
    let npbo = list(&raw[0], "Np·Bo 序列")?;
    let p = list(&raw[1], "地层压力 p 序列")?;
    let v = nums(&raw[2..9], &["原始压力 pi", "原始体积系数 Boi", "原油压缩系数 co", "水压缩系数 cw", "岩石压缩系数 cp", "束缚水饱和度 Swc", "参与拟合点数 n"])?;
    let npts = v[6].max(0.0).round() as usize;
    let r = c::indicator_reserve(&npbo, &p, v[0], v[1], v[2], v[3], v[4], v[5], npts)?;
    let rows = vec![
        Row::new("油藏容积压缩系数 c_c", fmt_num(r.c_c), "MPa⁻¹").note("(Swc·cw + cp)/(1−Swc)"),
        Row::new("综合压缩系数 c_eff", fmt_num(r.c_eff), "MPa⁻¹").note("[(1−Swc)co + Swc·cw + cp]/(1−Swc)"),
        Row::new("回归斜率（通过原点）", fmt_num(r.slope), "m³/MPa").note("N·Boi·c_eff"),
        Row::new("参与拟合点数", format!("{}", r.n_used), "个"),
        Row::new("动态地质储量 N", fmt_num(r.n_reserve / 1e4), "10⁴ m³").note("斜率/(Boi·c_eff)"),
        Row::new("动态地质储量 N", fmt_num(r.n_reserve), "m³"),
    ];
    Ok(CalcOut::ok("动态地质储量 N", fmt_num(r.n_reserve / 1e4), "10⁴ m³", rows).with_tip(
        "弹性驱动（未饱和油藏，p>pb）物质平衡：Np·Bo = N·Boi·c_eff·Δp，生产指示曲线 Np·Bo ~ Δp 为过原点直线，斜率 = N·Boi·c_eff。若油藏实际为水压驱动，只有初期压力高于饱和压力/尚未见水侵的直线段才可用（此时取前 n 个点拟合，如习题6.2 取 n=3）。",
    ))
}

fn run_elastic_recovery(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let v = nums(raw, &["Boi", "综合压缩系数 c_eff", "原始压力 pi", "泡点压力 pb", "泡点体积系数 Bob"])?;
    let (gap, er) = c::elastic_recovery(v[0], v[1], v[2], v[3], v[4])?;
    let rows = vec![
        Row::new("可利用压差 pi − pb", fmt_num(gap), "MPa"),
        Row::new("弹性采收率 E_R", fmt_num(er * 100.0), "%").note("Boi·c_eff·(pi−pb)/Bob"),
        Row::new("物理含义", "地层压力降到泡点前靠流体+岩石膨胀采出的储量比例".to_string(), ""),
    ];
    Ok(CalcOut::ok("弹性采收率 E_R", fmt_num(er * 100.0), "%", rows).with_tip(
        "未饱和油藏（pi>pb）的弹性采收率 = Boi·c_eff·(pi − pb)/Bob。弹性驱能量有限，采收率通常仅 1%~5%，因此未饱和油藏应尽早注水保持压力。",
    ))
}

fn run_water_drive(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 13)?;
    let v = nums(raw, &[
        "地质储量 N", "Boi", "油压缩系数 co", "水压缩系数 cw", "岩石压缩系数 cp", "束缚水饱和度 Swc",
        "原始压力 pi", "当前压力 p", "Np·Bo", "Wp·Bw", "Winj·Bw", "当前流压 pwf", "静水柱压力 pwfs",
    ])?;
    let w = c::water_drive_state(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12])?;
    let rows = vec![
        Row::new("压降 Δp = pi − p", fmt_num(w.dp), "MPa"),
        Row::new("综合压缩系数 c_eff", fmt_num(w.c_eff), "MPa⁻¹"),
        Row::new("地下存水量 W", fmt_num(w.w_store / 1e4), "10⁴ m³").note("Np·Bo − N·Boi·c_eff·Δp"),
        Row::new("天然水侵量 We", fmt_num(w.we / 1e4), "10⁴ m³").note("W − Winj·Bw + Wp·Bw"),
        Row::new("地下亏空体积", fmt_num(w.voidage / 1e4), "10⁴ m³").note("Np·Bo + Wp·Bw − Winj·Bw"),
        Row::new("亏空程度", fmt_num(w.voidage_ratio * 100.0), "%").note("亏空体积/(N·Boi)"),
        Row::new("存水系数 ω", fmt_num(w.omega), "—").note("W/(N·Boi)"),
        Row::new("水侵系数 ω_e", fmt_num(w.omega_e), "—").note("We/(N·Boi)"),
        Row::new("驱动指数 DI_o（油膨胀）", fmt_num(w.di_o * 100.0), "%"),
        Row::new("驱动指数 DI_c（岩石+水膨胀）", fmt_num(w.di_c * 100.0), "%"),
        Row::new("驱动指数 DI_e（水侵）", fmt_num(w.di_e * 100.0), "%"),
        Row::new("驱动指数 DI_inj（注入水）", fmt_num(w.di_inj * 100.0), "%"),
        Row::new("驱动指数合计", fmt_num((w.di_o + w.di_c + w.di_e + w.di_inj) * 100.0), "%").note("应等于 100%"),
        Row::new("累计注采比 R_cip", fmt_num(w.r_cip), "—").note("Winj·Bw/(Np·Bo + Wp·Bw)"),
        Row::new("压力保持水平 p/pi", fmt_num(w.p_maintain * 100.0), "%"),
        Row::new("压力下降程度", fmt_num(w.p_drop * 100.0), "%"),
        Row::new("能量指数 I = pwf/pwfs", if w.energy_index.is_finite() { fmt_num(w.energy_index) } else { "—".to_string() }, "—").note("I<1 需人工补充能量"),
    ];
    Ok(CalcOut::ok("天然水侵量 We", fmt_num(w.we / 1e4), "10⁴ m³", rows).with_tip(
        "水压驱动物质平衡：Np·Bo = N·Boi·c_eff·Δp + W（W 为地下存水量）。W 扣除注入水、加上采出水即天然水侵量 We。四项驱动指数（油膨胀、岩石-水膨胀、水侵、注入水）之和恒为 1，可定量判断驱动类型；累计注采比接近 1 表示注采平衡。N、Np·Bo、Wp·Bw、Winj·Bw 用 m³（Np 为地面体积×体积系数）。",
    ))
}

fn run_general(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 16)?;
    let v = nums(raw, &[
        "地质储量 N", "Boi", "Bo", "Bg", "Bgi", "Rp", "Rs", "Rsi", "气顶指数 m", "岩石压缩系数 cp",
        "水压缩系数 cw", "束缚水饱和度 Swc", "压降 Δp", "水侵量 We", "Wp·Bw", "Winj·Bw",
    ])?;
    let g = c::general_mb(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12], v[13], v[14], v[15])?;
    let rows = vec![
        Row::new("弹性+溶解气+气顶膨胀项", fmt_num(g.elastic_term / 1e4), "10⁴ m³"),
        Row::new("净侵入量 We + Winj·Bw − Wp·Bw", fmt_num(g.net_influx / 1e4), "10⁴ m³"),
        Row::new("物质平衡右端项", fmt_num(g.rhs / 1e4), "10⁴ m³"),
        Row::new("分母 Bo + (Rp − Rs)·Bg", fmt_num(g.denom), "m³/m³"),
        Row::new("累产油量 Np", fmt_num(g.np / 1e4), "10⁴ m³"),
    ];
    Ok(CalcOut::ok("累产油量 Np", fmt_num(g.np / 1e4), "10⁴ m³", rows).with_tip(
        "式(6.3.28)是油藏物质平衡的综合通式：包含油相膨胀、岩石与束缚水膨胀、气顶膨胀、溶解气释放、水侵与注采项，适用于未饱和/饱和、气顶、溶解气驱、水压驱动等各种油藏。m 为气顶地下体积与油区体积之比（无气顶 m=0）；Rp 为目前累积生产气油比，Rs 为当前溶解气油比。",
    ))
}

fn run_fetkovich(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let wei = nums(&raw[0..1], &["最大水侵量 Wei"])?[0];
    let pi = nums(&raw[1..2], &["原始压力 pi"])?[0];
    let p = list(&raw[2], "各阶段压力 p")?;
    let dt = list(&raw[3], "各阶段时间间隔 Δt")?;
    let je = nums(&raw[4..5], &["水侵指数 Je"])?[0];
    let f = c::fetkovich_steps(wei, pi, &p, &dt, je)?;
    let mut rows = vec![Row::new("阶段数", format!("{}", f.steps.len()), "段")];
    for (i, (dwe, pbar)) in f.steps.iter().enumerate() {
        rows.push(Row::new(format!("第 {} 阶段水侵增量 ΔWe", i + 1), fmt_num(*dwe / 1e4), "10⁴ m³"));
        rows.push(Row::new(format!("第 {} 阶段末平均地层压力 p̄", i + 1), fmt_num(*pbar), "MPa"));
    }
    Ok(CalcOut::ok("累计水侵量 ΣWe", fmt_num(f.total / 1e4), "10⁴ m³", rows).with_tip(
        "Fetkovich 水侵模型：ΔWe = (Wei/pi)(p̄_{i−1} − p_i)[1 − e^(−Je·pi·Δt/Wei)]，p̄_i = pi(1 − ΣWe/Wei)。Wei 为最大水侵量（有限水体 Vw·c_t·pi），Je 为水侵指数。适用于有限封闭水体、地层压力阶段性变化的水侵计算。Wei 用 m³，压力 MPa，Δt 用 d。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "elastic-indicator",
            chapter: CH,
            title: "弹性驱动指示曲线求动态地质储量",
            subtitle: "对 Np·Bo 与压降 Δp=pi−p 做过原点最小二乘回归，由斜率求动态地质储量；可取前 n 点拟合初期弹性直线段。",
            duty: "储量评估 · 动态分析 · 物质平衡法标定储量",
            formulas: &[
                r#"N_p B_o = N B_{oi} c_{\mathrm{eff}}\,\Delta p \qquad \Delta p = p_i - p"#,
                r#"c_{\mathrm{eff}} = \frac{(1-S_{wc})c_o + S_{wc}c_w + c_p}{1-S_{wc}} \qquad c_c = \frac{S_{wc}c_w + c_p}{1-S_{wc}}"#,
                r#"\text{斜率} = N B_{oi} c_{\mathrm{eff}} \;\Rightarrow\; N = \frac{\text{斜率}}{B_{oi} c_{\mathrm{eff}}}"#,
            ],
            notes: "仅适用于未饱和油藏（pi>pb）的弹性驱动阶段，或水压驱动油藏的初期（未见水侵前）直线段。n 点填 0 表示用全部数据点；若压力后期回升（如习题6.2 第12年 p=27.6 已回升），应取前几个点（习题6.2 取 n=3）拟合。Np·Bo 用 m³。",
            fields: &[
                FieldSpec { key: "npbo", label: "Np·Bo 序列", unit: "m³ 逗号分隔", default: "11310, 23055, 33060, 43790, 53360" },
                FieldSpec { key: "p", label: "压力 p 序列", unit: "MPa 逗号分隔", default: "33.31, 33.05, 32.83, 32.59, 32.38" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "33.56" },
                FieldSpec { key: "boi", label: "原始体积系数 Boi", unit: "m³/m³", default: "1.45" },
                FieldSpec { key: "co", label: "原油压缩系数 co", unit: "MPa⁻¹", default: "0.0018" },
                FieldSpec { key: "cw", label: "水压缩系数 cw", unit: "MPa⁻¹", default: "0.0004" },
                FieldSpec { key: "cp", label: "岩石压缩系数 cp", unit: "MPa⁻¹", default: "0.0001" },
                FieldSpec { key: "swc", label: "束缚水饱和度 Swc", unit: "小数", default: "0.25" },
                FieldSpec { key: "npts", label: "参与拟合点数 n", unit: "0=全部", default: "0" },
            ],
            examples: &[
                ExamplePreset {
                    title: "习题6.1 · 弹性驱动油藏生产指示曲线",
                    source: "习题6.1",
                    expect: "教材答案：c_eff=0.0020667 MPa⁻¹，斜率=45208.4 m³/MPa，N=1508.6×10⁴ m³",
                    pairs: &[
                        ("npbo", "11310, 23055, 33060, 43790, 53360"),
                        ("p", "33.31, 33.05, 32.83, 32.59, 32.38"),
                        ("pi", "33.56"), ("boi", "1.45"), ("co", "0.0018"), ("cw", "0.0004"), ("cp", "0.0001"), ("swc", "0.25"), ("npts", "0"),
                    ],
                },
                ExamplePreset {
                    title: "习题6.2 · 水压驱动初期直线段（前 3 点）",
                    source: "习题6.2",
                    expect: "教材答案：c_eff=0.0010667 MPa⁻¹，斜率=244082 m³/MPa，N=19068.9×10⁴ m³",
                    pairs: &[
                        ("npbo", "47700, 190000, 487400, 1063400, 1605000, 2509000, 3354000, 4186000, 5018000, 5759000, 6396000, 6916000"),
                        ("p", "30.0, 29.3, 28.26, 26.9, 26.1, 25.4, 25.3, 25.4, 25.8, 26.3, 26.9, 27.6"),
                        ("pi", "30.2"), ("boi", "1.2"), ("co", "0.0008"), ("cw", "0.0004"), ("cp", "0.0001"), ("swc", "0.25"), ("npts", "3"),
                    ],
                },
            ],
            run: run_indicator,
        },
        ToolSpec {
            id: "elastic-recovery",
            chapter: CH,
            title: "弹性采收率（压降至泡点）",
            subtitle: "未饱和油藏地层压力从原始压力降到泡点压力时，靠油、水、岩石膨胀采出的地质储量比例。",
            duty: "开发方案 · 动态分析 · 驱动能量评价",
            formulas: &[
                r#"E_R = \frac{B_{oi}\,c_{\mathrm{eff}}\,(p_i - p_b)}{B_{ob}}"#,
            ],
            notes: "Bob 为泡点压力下的原油体积系数，近似可取 Boi。弹性驱采收率通常只有 1%~5%，能量有限；未饱和油藏应尽早注水补能。",
            fields: &[
                FieldSpec { key: "boi", label: "原始体积系数 Boi", unit: "m³/m³", default: "1.45" },
                FieldSpec { key: "ceff", label: "综合压缩系数 c_eff", unit: "MPa⁻¹", default: "0.00206667" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "33.56" },
                FieldSpec { key: "pb", label: "泡点压力 pb", unit: "MPa", default: "25" },
                FieldSpec { key: "bob", label: "泡点体积系数 Bob", unit: "m³/m³", default: "1.45" },
            ],
            examples: &[ExamplePreset {
                title: "习题6.1 · 弹性采收率",
                source: "习题6.1",
                expect: "教材答案：pi−pb=8.56 MPa，弹性采收率 E_R=1.769%",
                pairs: &[("boi", "1.45"), ("ceff", "0.00206667"), ("pi", "33.56"), ("pb", "25"), ("bob", "1.45")],
            }],
            run: run_elastic_recovery,
        },
        ToolSpec {
            id: "water-drive-balance",
            chapter: CH,
            title: "水压驱动物质平衡、驱动指数与注采比",
            subtitle: "由地质储量、压缩系数、压力与累产数据求地下存水量、天然水侵量、亏空体积、四项驱动指数、累计注采比与能量指数。",
            duty: "动态分析 · 开发方案 · 注采平衡分析 · 驱动类型判别",
            formulas: &[
                r#"W = N_p B_o - N B_{oi} c_{\mathrm{eff}}(p_i - p) \qquad W_e = W - W_{inj}B_w + W_p B_w"#,
                r#"\begin{aligned} &DI_o = \frac{N B_{oi} c_o \Delta p}{E_t},\quad DI_c = \frac{N B_{oi} c_c \Delta p}{E_t},\quad DI_e = \frac{W_e}{E_t},\quad DI_{inj} = \frac{W_{inj}B_w}{E_t}\\ &E_t = N_p B_o + W_p B_w \end{aligned}"#,
                r#"R_{cip} = \frac{W_{inj}B_w}{N_p B_o + W_p B_w} \qquad I = \frac{p_{wf}}{p_{wfs}}"#,
            ],
            notes: "四项驱动指数之和恒为 1，可定量判别驱动类型；累计注采比 R_cip 越接近 1 注采越平衡；压力保持水平 p/pi 反映能量补充；能量指数 I<1 说明需人工补充能量。N、Np·Bo、Wp·Bw、Winj·Bw 均用 m³；pwfs 为静水柱压力（用于计算能量指数）。",
            fields: &[
                FieldSpec { key: "n", label: "地质储量 N", unit: "m³", default: "190688941.39" },
                FieldSpec { key: "boi", label: "原始体积系数 Boi", unit: "m³/m³", default: "1.2" },
                FieldSpec { key: "co", label: "原油压缩系数 co", unit: "MPa⁻¹", default: "0.0008" },
                FieldSpec { key: "cw", label: "水压缩系数 cw", unit: "MPa⁻¹", default: "0.0004" },
                FieldSpec { key: "cp", label: "岩石压缩系数 cp", unit: "MPa⁻¹", default: "0.0001" },
                FieldSpec { key: "swc", label: "束缚水饱和度 Swc", unit: "小数", default: "0.25" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "30.2" },
                FieldSpec { key: "p", label: "当前压力 p", unit: "MPa", default: "27.6" },
                FieldSpec { key: "npbo", label: "Np·Bo", unit: "m³", default: "6916000" },
                FieldSpec { key: "wpbw", label: "Wp·Bw", unit: "m³", default: "247000" },
                FieldSpec { key: "winjbw", label: "Winj·Bw", unit: "m³", default: "1500000" },
                FieldSpec { key: "pwf", label: "当前流压 pwf", unit: "MPa", default: "27.6" },
                FieldSpec { key: "pwfs", label: "静水柱压力 pwfs", unit: "MPa", default: "20" },
            ],
            examples: &[
                ExamplePreset {
                    title: "习题6.2 · 第12年末存水量、水侵量与驱动指数",
                    source: "习题6.2",
                    expect: "教材答案：W=628.14×10⁴m³，We=502.84×10⁴m³，亏空 566.3×10⁴m³；DI_o=6.64%，DI_c=2.21%，DI_e=70.20%，DI_inj=20.94%；R_cip=0.2094，能量指数 1.38",
                    pairs: &[
                        ("n", "190688941.39"), ("boi", "1.2"), ("co", "0.0008"), ("cw", "0.0004"), ("cp", "0.0001"), ("swc", "0.25"),
                        ("pi", "30.2"), ("p", "27.6"), ("npbo", "6916000"), ("wpbw", "247000"), ("winjbw", "1500000"), ("pwf", "27.6"), ("pwfs", "20"),
                    ],
                },
                ExamplePreset {
                    title: "习题6.1 · 末点物质平衡与能量指数",
                    source: "习题6.1",
                    expect: "教材答案：W=We=14.12 m³，DI_o=87.07%，DI_c=12.90%，DI_e=0.03%，DI_inj=0；压力保持水平 96.48%，能量指数 2.159",
                    pairs: &[
                        ("n", "15086219.1"), ("boi", "1.45"), ("co", "0.0018"), ("cw", "0.0004"), ("cp", "0.0001"), ("swc", "0.25"),
                        ("pi", "33.56"), ("p", "32.38"), ("npbo", "53360"), ("wpbw", "0"), ("winjbw", "0"), ("pwf", "32.38"), ("pwfs", "15"),
                    ],
                },
            ],
            run: run_water_drive,
        },
        ToolSpec {
            id: "general-material-balance",
            chapter: CH,
            title: "综合驱动物质平衡通式（式6.3.28）",
            subtitle: "由油、气、水、岩石物性、气顶指数、溶解气与注采数据，用物质平衡通式正算累产油量 Np。",
            duty: "动态分析 · 开发方案 · 科研项目专题",
            formulas: &[
                r#"\begin{aligned} N_p\left[B_o + (R_p - R_s)B_g\right] ={}& N B_{oi}\Big[\frac{B_o - B_{oi}}{B_{oi}} + \frac{(1+m)c_p \Delta p}{1-S_{wc}} \\ & + \frac{(1+m)S_{wc}c_w\Delta p}{1-S_{wc}} + m\left(\frac{B_g}{B_{gi}} - 1\right) + \frac{(R_{si}-R_s)B_g}{B_{oi}}\Big] \\ & + W_e + W_{inj}B_w - W_p B_w \end{aligned}"#,
            ],
            notes: "物质平衡综合通式（零维模型）：包含油相膨胀、岩石/束缚水膨胀、气顶膨胀、溶解气逸出、水侵、注水、产水各项；m 为气顶地下体积/油区体积（无气顶 m=0），Rp 为累积生产气油比（m³/m³），Rs、Rsi 为当前/原始溶解气油比，Bg、Bgi 为当前/原始天然气体积系数。本工具预置自编算例（非教材习题）。",
            fields: &[
                FieldSpec { key: "n", label: "地质储量 N", unit: "m³", default: "10000000" },
                FieldSpec { key: "boi", label: "Boi", unit: "m³/m³", default: "1.2" },
                FieldSpec { key: "bo", label: "Bo", unit: "m³/m³", default: "1.25" },
                FieldSpec { key: "bg", label: "Bg", unit: "m³/m³", default: "0.008" },
                FieldSpec { key: "bgi", label: "Bgi", unit: "m³/m³", default: "0.004" },
                FieldSpec { key: "rp", label: "累积生产气油比 Rp", unit: "m³/m³", default: "140" },
                FieldSpec { key: "rs", label: "当前溶解气油比 Rs", unit: "m³/m³", default: "95" },
                FieldSpec { key: "rsi", label: "原始溶解气油比 Rsi", unit: "m³/m³", default: "120" },
                FieldSpec { key: "m", label: "气顶指数 m", unit: "—", default: "0.6" },
                FieldSpec { key: "cp", label: "岩石压缩系数 cp", unit: "MPa⁻¹", default: "0.0001" },
                FieldSpec { key: "cw", label: "水压缩系数 cw", unit: "MPa⁻¹", default: "0.0004" },
                FieldSpec { key: "swc", label: "束缚水饱和度 Swc", unit: "小数", default: "0.25" },
                FieldSpec { key: "dp", label: "压降 Δp", unit: "MPa", default: "5" },
                FieldSpec { key: "we", label: "水侵量 We", unit: "m³", default: "2000000" },
                FieldSpec { key: "wpbw", label: "Wp·Bw", unit: "m³", default: "500000" },
                FieldSpec { key: "winjbw", label: "Winj·Bw", unit: "m³", default: "1000000" },
            ],
            examples: &[ExamplePreset {
                title: "自编算例（式6.3.28）· 综合驱动通式正算 Np",
                source: "自编算例",
                expect: "该组自设数据：弹性项=972.56×10⁴m³，净侵入=250×10⁴m³，分母=1.61，Np=759.35×10⁴m³（非教材习题答案）",
                pairs: &[
                    ("n", "10000000"), ("boi", "1.2"), ("bo", "1.25"), ("bg", "0.008"), ("bgi", "0.004"), ("rp", "140"), ("rs", "95"), ("rsi", "120"),
                    ("m", "0.6"), ("cp", "0.0001"), ("cw", "0.0004"), ("swc", "0.25"), ("dp", "5"), ("we", "2000000"), ("wpbw", "500000"), ("winjbw", "1000000"),
                ],
            }],
            run: run_general,
        },
        ToolSpec {
            id: "fetkovich-influx",
            chapter: CH,
            title: "Fetkovich 离散水侵量计算",
            subtitle: "由最大水侵量 Wei、原始压力、逐阶段地层压力与时间间隔，用 Fetkovich 模型逐段计算水侵增量、累计水侵量与平均地层压力。",
            duty: "动态分析 · 水体评价 · 产量规划",
            formulas: &[
                r#"\Delta W_{e,i} = \frac{W_{ei}}{p_i}\,(\bar{p}_{i-1} - p_i)\left[1 - \exp\!\left(-\frac{J_e\,p_i\,\Delta t_i}{W_{ei}}\right)\right]"#,
                r#"\bar{p}_i = p_i\left(1 - \frac{\sum W_e}{W_{ei}}\right) \qquad (\bar{p}_0 = p_i)"#,
            ],
            notes: "Fetkovich 模型把有限封闭水体视为恒定水侵指数 Je 的“水箱”，适用于压力阶段性变化（如逐年压降）的水侵计算。Wei = V_w·c_t·p_i（最大水侵量），Wei 用 m³、Δt 用 d、压力 MPa。本工具预置自编算例（非教材习题）。",
            fields: &[
                FieldSpec { key: "wei", label: "最大水侵量 Wei", unit: "m³", default: "7500000" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "30" },
                FieldSpec { key: "p", label: "各阶段压力序列", unit: "MPa 逗号分隔", default: "27, 25" },
                FieldSpec { key: "dt", label: "各阶段时间间隔序列", unit: "d 逗号分隔", default: "500, 500" },
                FieldSpec { key: "je", label: "水侵指数 Je", unit: "m³/(MPa·d)", default: "20" },
            ],
            examples: &[ExamplePreset {
                title: "自编算例（式6.6.37–6.6.43）· 两阶段离散水侵量",
                source: "自编算例",
                expect: "该组自设数据：ΔWe1=2.941×10⁴m³，ΔWe2=4.786×10⁴m³，ΣWe=7.727×10⁴m³，p̄1=29.882 MPa，p̄2=29.691 MPa（非教材习题答案）",
                pairs: &[("wei", "7500000"), ("pi", "30"), ("p", "27, 25"), ("dt", "500, 500"), ("je", "20")],
            }],
            run: run_fetkovich,
        },
    ]
}