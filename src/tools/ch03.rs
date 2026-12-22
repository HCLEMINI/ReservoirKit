//! 第 3 章 油气藏岩石 计算器：物性统计、非均质性、压缩系数、毛管压力、相渗端点、应力敏感。

use crate::calc::ch03 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第3章 油气藏岩石";

fn run_porosity(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 1)?;
    let vals = list(&raw[0], "孔隙度样本 φ")?;
    let s = c::porosity_stats(&vals)?;
    let rows = vec![
        Row::new("算术平均 φ̄", fmt_num(s.mean), "%").note("式3.1.14"),
        Row::new("总体标准差 σ", fmt_num(s.sigma), "%").note("分母 n"),
        Row::new("变异系数 V", fmt_num(s.cv), "无量纲").note(s.grade),
        Row::new("极差 R", fmt_num(s.range), "%").note("max−min"),
        Row::new("几何平均", fmt_num(s.geo), "%").note("式3.1.15"),
        Row::new("调和平均", fmt_num(s.harm), "%").note("式3.1.17"),
    ];
    Ok(CalcOut::ok("平均孔隙度 φ̄", fmt_num(s.mean), "%", rows)
        .with_tip("孔隙度呈正态分布时取算术平均；变异系数 V=σ/φ̄ 分级：<0.3 弱、0.3–0.7 中等、0.7–1.0 强、>1.0 超强非均质。"))
}

fn run_perm(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 1)?;
    let vals = list(&raw[0], "渗透率样本 k")?;
    let s = c::perm_stats(&vals)?;
    let rows = vec![
        Row::new("算术平均 k̄", fmt_num(s.mean), "mD").note("式3.2.15"),
        Row::new("总体标准差 σk", fmt_num(s.sigma), "mD"),
        Row::new("变异系数 Vk", fmt_num(s.cv), "无量纲").note(s.grade),
        Row::new("突进系数 Tk", fmt_num(s.tk), "无量纲").note("kmax/k̄"),
        Row::new("极比 Rmm", fmt_num(s.rmm), "无量纲").note("kmax/kmin"),
        Row::new("极差", fmt_num(s.range), "mD"),
    ];
    Ok(CalcOut::ok("渗透率变异系数 Vk", fmt_num(s.cv), "无量纲", rows)
        .with_tip("教材以 Vk 评价非均质性：<0.3 弱、0.3–0.7 中等、0.7–1.0 强、>1.0 超强；Tk 越接近 1 越均质。"))
}

fn run_compress(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["岩石弹性模量 E", "泊松比 ν", "孔隙度 φ"])?;
    let (cs, cp) = c::rock_compressibility(v[0], v[1], v[2])?;
    let rows = vec![
        Row::new("骨架压缩系数 c_s", fmt_num(cs), "MPa⁻¹").note("式3.5.19"),
        Row::new("岩石压缩系数 c_p", fmt_num(cp), "MPa⁻¹").note("式3.5.23/24"),
        Row::new("换算 c_p", fmt_num(cp * 1.0e4), "10⁻⁴ MPa⁻¹"),
    ];
    Ok(CalcOut::ok("岩石压缩系数 c_p", fmt_num(cp), "MPa⁻¹", rows)
        .with_tip("李传亮(2003)：E_s=E/(1−φ)，c_s=3(1−2ν)/E_s，c_p=φ/(1−φ)·c_s；孔隙度越大、岩石越软，c_p 越大。"))
}

fn run_capillary(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 4)?;
    let v = nums(raw, &["界面张力 σ", "润湿角 θ", "孔喉半径 r", "密度差 Δρ"])?;
    let (pc, h) = c::capillary_rise(v[0], v[1], v[2], v[3])?;
    let rows = vec![
        Row::new("毛管压力 Pc", fmt_num(pc), "MPa").note("Laplace"),
        Row::new("毛管上升高度 h", fmt_num(h), "m").note("h=Pc/(Δρg)"),
    ];
    Ok(CalcOut::ok("毛管压力 Pc", fmt_num(pc), "MPa", rows)
        .with_tip("Pc=2σcosθ/r；油水界面过渡带高度与毛管压力成正比、与油水密度差成反比。"))
}

fn run_relperm(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["束缚水饱和度 Swc", "残余油饱和度 Sor", "端点水相相渗 Krw(Sor)"])?;
    let (ed, width) = c::relperm_endpoints(v[0], v[1])?;
    let rows = vec![
        Row::new("驱油效率 Ed", fmt_num(ed * 100.0), "%").note("(1−Swc−Sor)/(1−Swc)"),
        Row::new("两相共流区宽度 ΔSw", fmt_num(width), "小数").note("1−Swc−Sor"),
        Row::new("残余油饱和度 Sor", fmt_num(v[1]), "小数"),
        Row::new("端点水相相渗 Krw(Sor)", fmt_num(v[2]), "小数").note("教材图版读值"),
    ];
    Ok(CalcOut::ok("驱油效率 Ed", fmt_num(ed * 100.0), "%", rows).with_tip(
        "端点（Swc 处 Kro=1、Sor 处 Krw=Krw(Sor)）与共流区宽度决定水驱油效率及含水上升快慢。",
    ))
}

fn run_stress(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["应力敏感系数 b", "孔隙度 φ", "压降 Δp"])?;
    let (si, grade) = c::stress_sensitivity(v[0], v[1], v[2])?;
    let rows = vec![
        Row::new("应力敏感指数 SI_p", fmt_num(si), "小数").note("1−exp(−bφΔp)"),
        Row::new("敏感程度分级", grade.to_string(), "").note("李传亮 2005"),
    ];
    Ok(CalcOut::ok("应力敏感指数 SI_p", fmt_num(si), "小数", rows)
        .with_tip("评价统一取 Δp=10 MPa：SI≤0.1 弱敏感、0.1–0.3 中等、0.3–0.5 强、>0.5 超强。"))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "porosity-stats",
            chapter: CH,
            title: "孔隙度统计与平均",
            subtitle: "岩心孔隙度样本的算术/几何/调和平均、总体标准差、变异系数、极差与非均质分级。",
            duty: "储量评估 · 开发方案",
            formulas: &[
                r#"\bar{\varphi} = \frac{\sum \varphi_i}{n} \qquad \sigma = \sqrt{\frac{\sum(\varphi_i - \bar{\varphi})^2}{n}} \qquad V = \frac{\sigma}{\bar{\varphi}}"#,
                r#"\text{几何平均}\ \ \varphi_G = \exp\!\left(\frac{\sum \ln \varphi_i}{n}\right) \qquad \text{调和平均}\ \ \varphi_H = \frac{n}{\sum (1/\varphi_i)}"#,
            ],
            notes: "输入用百分数（如 8,10,14…）。教材采用总体标准差（除以 n）。正态分布取算术平均，对数正态取几何平均，串联流动取调和平均。变异系数分级：<0.3 弱、0.3–0.7 中等、0.7–1.0 强、>1.0 超强非均质。",
            fields: &[FieldSpec { key: "phi_list", label: "孔隙度样本", unit: "% 逗号分隔", default: "8,10,10,14,14,14,16,16,18" }],
            examples: &[ExamplePreset {
                title: "习题3.5 · 9块岩心孔隙度统计",
                source: "习题3.5",
                expect: "教材答案：φ̄ = 13.33%，σ = 3.127%，V = 0.2345（弱非均质）",
                pairs: &[("phi_list", "8,10,10,14,14,14,16,16,18")],
            }],
            run: run_porosity,
        },
        ToolSpec {
            id: "perm-stats",
            chapter: CH,
            title: "渗透率非均质性统计",
            subtitle: "渗透率样本的均值、标准差、变异系数、突进系数、极比与级差。",
            duty: "动态分析 · 开发技术政策",
            formulas: &[
                r#"V_k = \frac{\sigma_k}{\bar{k}} \qquad T_k = \frac{k_{\max}}{\bar{k}} \qquad R_{mm} = \frac{k_{\max}}{k_{\min}}"#,
                r#"\text{极差} = k_{\max} - k_{\min} \qquad \bar{k} = \frac{\sum k_i}{n}"#,
            ],
            notes: "渗透率服从对数正态分布，教材用变异系数 Vk 综合表征层内/层间非均质：<0.3 弱、0.3–0.7 中等、0.7–1.0 强、>1.0 超强；突进系数 Tk 越接近 1 越均质，极比 Rmm 反映最大最小差异。",
            fields: &[FieldSpec { key: "k_list", label: "渗透率样本", unit: "mD 逗号分隔", default: "6,10,10,20,20,20,30,30,40" }],
            examples: &[ExamplePreset {
                title: "习题3.5 · 9块岩心渗透率统计",
                source: "习题3.5",
                expect: "教材答案：k̄ = 20.67 mD，Vk = 0.508（中等非均质），Tk = 1.935，Rmm = 6.667",
                pairs: &[("k_list", "6,10,10,20,20,20,30,30,40")],
            }],
            run: run_perm,
        },
        ToolSpec {
            id: "rock-compress",
            chapter: CH,
            title: "岩石压缩系数（弹性模量法）",
            subtitle: "由岩石弹性模量、泊松比与孔隙度计算骨架压缩系数与岩石压缩系数。",
            duty: "开发方案 · 数值模拟",
            formulas: &[
                r#"E_s = \frac{E}{1-\varphi} \qquad c_s = \frac{3(1-2\nu)}{E_s}"#,
                r#"c_p = \frac{\varphi}{1-\varphi}\,c_s = \frac{3(1-2\nu)\,\varphi}{E}"#,
            ],
            notes: "李传亮(2003)本体变形模型：孔隙度越大、骨架越软，岩石压缩系数越大；Hall 图版经验式 c_p=2.587×10⁻⁴/φ^0.4358 被教材指出在低孔隙度时严重偏大，仅作历史对比。",
            fields: &[
                FieldSpec { key: "E", label: "岩石弹性模量 E", unit: "MPa", default: "50000" },
                FieldSpec { key: "nu", label: "泊松比 ν", unit: "无量纲", default: "0.3" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.1" },
            ],
            examples: &[
                ExamplePreset {
                    title: "习题3.51 · 砂岩压缩系数",
                    source: "习题3.51",
                    expect: "教材答案：c_s = 2.16×10⁻⁵ MPa⁻¹，c_p = 2.4×10⁻⁶ MPa⁻¹（0.024×10⁻⁴）",
                    pairs: &[("E", "50000"), ("nu", "0.3"), ("phi", "0.1")],
                },
                ExamplePreset {
                    title: "表3.5.1 · 砂岩压缩系数复核",
                    source: "教材表3.5.1",
                    expect: "参考结果：c_s = 7.738×10⁻⁵ MPa⁻¹，c_p = 1.366×10⁻⁵ MPa⁻¹（0.137×10⁻⁴）",
                    pairs: &[("E", "14500"), ("nu", "0.28"), ("phi", "0.15")],
                },
            ],
            run: run_compress,
        },
        ToolSpec {
            id: "capillary",
            chapter: CH,
            title: "毛管压力与孔喉（Laplace）",
            subtitle: "由界面张力、润湿角与孔喉半径求毛管压力，并换算空气-水毛管上升高度。",
            duty: "开发方案 · 储量评估",
            formulas: &[
                r#"P_c = \frac{2\,\sigma\,\cos\theta}{r}"#,
                r#"h = \frac{P_c}{\Delta\rho\,g}\quad(g = 9.81\ \mathrm{m/s^2})"#,
            ],
            notes: "σ 界面张力(N/m)，θ 润湿角(°)，r 孔喉半径(μm)，Δρ 两相密度差(g/cm³)。毛管压力与孔喉半径成反比：孔喉越细，Pc 越大，油水过渡带越厚。压汞曲线需按 σ、θ 换算到油藏条件。",
            fields: &[
                FieldSpec { key: "sigma", label: "界面张力 σ", unit: "N/m", default: "0.072" },
                FieldSpec { key: "theta", label: "润湿角 θ", unit: "°", default: "10" },
                FieldSpec { key: "r", label: "孔喉半径 r", unit: "μm", default: "5" },
                FieldSpec { key: "drho", label: "密度差 Δρ", unit: "g/cm³", default: "1.0" },
            ],
            examples: &[ExamplePreset {
                title: "习题3.33 · 空气-水毛管上升高度",
                source: "习题3.33",
                expect: "教材答案：Pc = 0.02836 MPa，h = 2.891 m",
                pairs: &[("sigma", "0.072"), ("theta", "10"), ("r", "5"), ("drho", "1.0")],
            }],
            run: run_capillary,
        },
        ToolSpec {
            id: "relperm-end",
            chapter: CH,
            title: "相渗端点与驱油效率",
            subtitle: "由束缚水饱和度与残余油饱和度计算两相共流区宽度和驱油效率。",
            duty: "开发方案 · 动态分析",
            formulas: &[
                r#"E_d = \frac{1 - S_{wc} - S_{or}}{1 - S_{wc}}"#,
                r#"\Delta S_w = 1 - S_{wc} - S_{or}"#,
            ],
            notes: "相渗曲线端点（Swc 处 Kro=1，Sor 处 Krw=Krw(Sor)）与等渗点位置反映岩石润湿性；共流区越窄、端点相渗越低，水驱油效率越低、无水采收期越短。",
            fields: &[
                FieldSpec { key: "Swc", label: "束缚水 Swc", unit: "小数", default: "0.3" },
                FieldSpec { key: "Sor", label: "残余油 Sor", unit: "小数", default: "0.25" },
                FieldSpec { key: "krwor", label: "端点 Krw(Sor)", unit: "小数", default: "0.3" },
            ],
            examples: &[ExamplePreset {
                title: "习题3.35 · 油水相渗特征参数",
                source: "习题3.35",
                expect: "教材答案：Ed = 64.29%，共流区宽度 ΔSw = 0.45，Krw(Sor) = 0.30",
                pairs: &[("Swc", "0.3"), ("Sor", "0.25"), ("krwor", "0.3")],
            }],
            run: run_relperm,
        },
        ToolSpec {
            id: "stress-sens",
            chapter: CH,
            title: "应力敏感指数 SIp",
            subtitle: "由应力敏感系数 b、孔隙度与地层压降计算应力敏感指数并分级。",
            duty: "开发方案 · 数值模拟",
            formulas: &[
                r#"SI_p = 1 - \exp(-b\,\varphi\,\Delta p)"#,
                r#"\text{评价统一取}\quad \Delta p = 10\ \mathrm{MPa}"#,
            ],
            notes: "b 由岩心外应力敏感实验 k=k_o·exp(−b·σ_eff) 对 lnk–σ_eff 线性拟合得到(MPa⁻¹)。致密介质用本体孔隙度 φ，疏松介质发生结构变形时用触点孔隙度 φc。分级：≤0.1 弱、0.1–0.3 中等、0.3–0.5 强、>0.5 超强敏感。",
            fields: &[
                FieldSpec { key: "b", label: "敏感系数 b", unit: "MPa⁻¹", default: "0.0493032" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.1" },
                FieldSpec { key: "dp", label: "地层压降 Δp", unit: "MPa", default: "10" },
            ],
            examples: &[ExamplePreset {
                title: "习题3.65 · 外应力敏感实验评价",
                source: "习题3.65",
                expect: "教材答案：b = 0.0493 MPa⁻¹，SIp = 0.0481（弱敏感）",
                pairs: &[("b", "0.0493032"), ("phi", "0.1"), ("dp", "10")],
            }],
            run: run_stress,
        },
    ]
}