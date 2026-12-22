//! 第 1 章 油气藏概述 计算器：容积法油/气储量、流度与产能指数。

use crate::calc::ch01 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第1章 油气藏概述";

const LABELS_OIL: &[&str] = &["含油面积 A", "有效厚度 h", "孔隙度 φ", "束缚水 Swc", "原油密度 ρos", "体积系数 Boi"];
const LABELS_GAS: &[&str] = &["含气面积 A", "有效厚度 h", "孔隙度 φ", "束缚水 Swc", "地层压力 pi", "地层温度 Ti", "偏差因子 Zi"];
const LABELS_MOB: &[&str] = &["有效渗透率 k", "流体黏度 μ", "日产油量 q", "生产压差 Δp", "油层厚度 h"];

fn run_oil(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 6)?;
    let v = nums(raw, LABELS_OIL)?;
    let (n_t, n_m3, omega, unit) = c::oil_reserves(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let rows = vec![
        Row::new("原始地质储量 N", fmt_num(n_t), "10⁴ t").note("式1.4.6"),
        Row::new("原始地质储量 N", fmt_num(n_m3), "10⁴ m³").note("式1.4.2"),
        Row::new("储量丰度 Ωo", fmt_num(omega), "10⁴ t/km²").note("式1.4.10"),
        Row::new("单储系数 ωo", fmt_num(unit), "10⁴ t/(km²·m)").note("式1.4.11"),
    ];
    Ok(CalcOut::ok("石油地质储量 N", fmt_num(n_t), "10⁴ t", rows)
        .with_tip("容积法：N = 100·A·h·φ·(1−Swc)·ρos/Boi（A 用 km²，N 得 10⁴t）。"))
}

fn run_gas(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 7)?;
    let v = nums(raw, LABELS_GAS)?;
    let (g, bgi, omega, unit) = c::gas_reserves(v[0], v[1], v[2], v[3], v[4], v[5], v[6])?;
    let rows = vec![
        Row::new("地质储量 G", fmt_num(g), "10⁸ m³").note("式1.4.13/1.4.15"),
        Row::new("原始气体体积系数 Bgi", fmt_num(bgi), "无量纲").note("式1.4.14"),
        Row::new("储量丰度 Ωg", fmt_num(omega), "10⁸ m³/km²").note("式1.4.16"),
        Row::new("单储系数 ωg", fmt_num(unit), "10⁴ m³/(km²·m)").note("式1.4.17"),
    ];
    Ok(CalcOut::ok("天然气地质储量 G", fmt_num(g), "10⁸ m³", rows)
        .with_tip("Bgi = (p_sc/T_sc)·(Ti·Zi/pi)，标准条件取 p_sc=0.101325 MPa、T_sc=293.15 K、Z_sc=1。"))
}

fn run_mobility(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let v = nums(raw, LABELS_MOB)?;
    let (lambda, j, jh) = c::mobility_pi(v[0], v[1], v[2], v[3], v[4])?;
    let rows = vec![
        Row::new("流度 λ = k/μ", fmt_num(lambda), "mD/(mPa·s)"),
        Row::new("采油指数 J = q/Δp", fmt_num(j), "t/(d·MPa)"),
        Row::new("单位厚度采油指数 J/h", fmt_num(jh), "t/(d·MPa·m)"),
    ];
    Ok(CalcOut::ok("流度 λ", fmt_num(lambda), "mD/(mPa·s)", rows))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "oil-reserves",
            chapter: CH,
            title: "油藏地质储量（容积法）",
            subtitle: "由含油面积、有效厚度、孔隙度、束缚水饱和度、地面原油密度与体积系数计算地质储量、储量丰度与单储系数。",
            duty: "储量评估 · 开发方案",
            formulas: &[
                r#"N = 100\,A\,h\,\varphi\,(1-S_{wc})\,\frac{\rho_{os}}{B_{oi}}\quad(10^4\ \mathrm{t})"#,
                r#"\Omega_o = \frac{N}{A}\ \ (10^4\ \mathrm{t/km^2}) \qquad \omega_o = \frac{N}{A\,h}\ \ (10^4\ \mathrm{t/(km^2\cdot m)})"#,
            ],
            notes: "符号：A 含油面积(km²)、h 平均有效厚度(m)、φ 孔隙度(小数)、S_wc 束缚水饱和度(小数)、ρ_os 地面脱气原油密度(g/cm³=t/m³)、B_oi 原始原油体积系数。φ、S_wc 可由面积加权平均得到；容积法只算静态地质储量，可采储量需乘采收率。",
            fields: &[
                FieldSpec { key: "A", label: "含油面积 A", unit: "km²", default: "20" },
                FieldSpec { key: "h", label: "有效厚度 h", unit: "m", default: "25" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.15" },
                FieldSpec { key: "Swc", label: "束缚水 Swc", unit: "小数", default: "0.25" },
                FieldSpec { key: "rho", label: "原油密度 ρos", unit: "g/cm³", default: "0.85" },
                FieldSpec { key: "Boi", label: "体积系数 Boi", unit: "无量纲", default: "1.2" },
            ],
            examples: &[
                ExamplePreset {
                    title: "习题1.31 · 油藏储量与丰度",
                    source: "习题1.31",
                    expect: "教材答案：N = 3984.38×10⁴ t，Ωo = 199.22×10⁴ t/km²，ωo = 7.97×10⁴ t/(km²·m)",
                    pairs: &[("A", "20"), ("h", "25"), ("phi", "0.15"), ("Swc", "0.25"), ("rho", "0.85"), ("Boi", "1.2")],
                },
            ],
            run: run_oil,
        },
        ToolSpec {
            id: "gas-reserves",
            chapter: CH,
            title: "气藏地质储量（容积法）",
            subtitle: "原始地层压力、温度与偏差因子折算地面标准体积，计算气藏地质储量、储量丰度与单储系数。",
            duty: "储量评估 · 开发方案",
            formulas: &[
                r#"G = \frac{A\,h\,\varphi\,(1-S_{wc})}{B_{gi}} \qquad B_{gi} = \frac{p_{sc}}{T_{sc}\,Z_{sc}}\cdot\frac{T_i\,Z_i}{p_i}"#,
                r#"\Omega_g = \frac{G}{A} \qquad \omega_g = \frac{G}{A\,h}"#,
            ],
            notes: "符号：A 含气面积(km²)、h 有效厚度(m)、p_i 原始地层压力(MPa)、T_i 原始地层温度(K)、Z_i 原始偏差因子。标准条件取 p_sc=0.101325 MPa、T_sc=293.15 K、Z_sc=1；温度必须用热力学温度 K。",
            fields: &[
                FieldSpec { key: "A", label: "含气面积 A", unit: "km²", default: "20" },
                FieldSpec { key: "h", label: "有效厚度 h", unit: "m", default: "25" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.15" },
                FieldSpec { key: "Swc", label: "束缚水 Swc", unit: "小数", default: "0.25" },
                FieldSpec { key: "pi", label: "地层压力 pi", unit: "MPa", default: "30" },
                FieldSpec { key: "Ti", label: "地层温度 Ti", unit: "K", default: "353.15" },
                FieldSpec { key: "Zi", label: "偏差因子 Zi", unit: "无量纲", default: "0.92" },
            ],
            examples: &[
                ExamplePreset {
                    title: "习题1.32 · 气藏储量与丰度",
                    source: "习题1.32",
                    expect: "教材答案：G = 150.27×10⁸ m³，Bgi = 0.003743，Ωg = 7.51×10⁸ m³/km²",
                    pairs: &[("A", "20"), ("h", "25"), ("phi", "0.15"), ("Swc", "0.25"), ("pi", "30"), ("Ti", "353.15"), ("Zi", "0.92")],
                },
            ],
            run: run_gas,
        },
        ToolSpec {
            id: "mobility-pi",
            chapter: CH,
            title: "流度与采油（产能）指数",
            subtitle: "由渗透率与黏度求流度，由日产油量与生产压差求采油指数及单位厚度采油指数。",
            duty: "动态分析 · 开采特征",
            formulas: &[
                r#"\lambda = \frac{k}{\mu} \qquad J = \frac{q}{\Delta p} \qquad J_h = \frac{J}{h}"#,
                r#"\Delta p = p_r - p_{wf}\quad\text{（生产压差）}"#,
            ],
            notes: "λ 流度(mD/(mPa·s)) 反映岩石允许流体流动的能力；J 为采油指数(t/(d·MPa))；J·h 消除厚度影响便于井间对比。若用流度判断产能等级，注意教材按 μ 与 k 的组合分级。",
            fields: &[
                FieldSpec { key: "k", label: "有效渗透率 k", unit: "mD", default: "50" },
                FieldSpec { key: "mu", label: "流体黏度 μ", unit: "mPa·s", default: "2" },
                FieldSpec { key: "q", label: "日产油量 q", unit: "t/d", default: "15" },
                FieldSpec { key: "dp", label: "生产压差 Δp", unit: "MPa", default: "2" },
                FieldSpec { key: "h", label: "油层厚度 h", unit: "m", default: "20" },
            ],
            examples: &[ExamplePreset {
                title: "岗位指标算例 · 流度/产能指数",
                source: "补充算例（自设数据）",
                expect: "参考结果：λ = 25 mD/(mPa·s)，J = 7.5 t/(d·MPa)，J/h = 0.375",
                pairs: &[("k", "50"), ("mu", "2"), ("q", "15"), ("dp", "2"), ("h", "20")],
            }],
            run: run_mobility,
        },
    ]
}
