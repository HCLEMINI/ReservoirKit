//! 第 4 章 油气藏压力与温度 计算器：压力系数、温深方程、上覆/骨架/流体压力。

use crate::calc::ch04 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第4章 压力与温度";

fn run_pressure_state(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["实测地层压力 p_f", "储层埋深 D", "地层水密度 ρw"])?;
    let (pw, alpha, beta, class) = c::pressure_state(v[0], v[1], v[2])?;
    let rows = vec![
        Row::new("同深度静水压力 p_w", fmt_num(pw), "MPa").note("p_air+ρw·g·D"),
        Row::new("压力系数 α", fmt_num(alpha), "无量纲").note("p_f/p_w"),
        Row::new("超压系数 β", fmt_num(beta * 100.0), "%").note("α−1"),
        Row::new("压力状态", class.to_string(), "").note("<0.8 低压；0.8–1.2 正常"),
    ];
    Ok(CalcOut::ok("压力系数 α", fmt_num(alpha), "无量纲", rows)
        .with_tip("教材取 p_air=0.101325 MPa、g=9.8 m/s²；压力系数 <0.8 异常低压、0.8–1.2 正常压力、>1.2 异常高压。"))
}

fn run_geothermal(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["地表温度 T0", "地温梯度 G_T", "深度 D"])?;
    let (t, class) = c::geothermal(v[0], v[1], v[2])?;
    let rows = vec![
        Row::new("地层温度 T", fmt_num(t), "℃").note("T0+G_T·D/1000"),
        Row::new("地温梯度分级", class.to_string(), "").note("<25 低温；25–35 正常；>35 高温"),
    ];
    Ok(CalcOut::ok("地层温度 T", fmt_num(t), "℃", rows))
}

fn run_overburden(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 4)?;
    let v = nums(raw, &["深度 D", "孔隙度 φ", "地层水密度 ρw", "骨架密度 ρs"])?;
    let (rho_r, pw, ps, pob) = c::overburden_stresses(v[0], v[1], v[2], v[3])?;
    let rows = vec![
        Row::new("上覆岩石平均密度 ρr", fmt_num(rho_r), "g/cm³").note("(1−φ)ρs+φρw"),
        Row::new("流体压力 p_w", fmt_num(pw), "MPa").note("p_air+ρw·g·D"),
        Row::new("骨架应力 p_s", fmt_num(ps), "MPa").note("p_air+ρs·g·D"),
        Row::new("上覆压力 p_ob", fmt_num(pob), "MPa").note("(1−φ)p_s+φp_w"),
    ];
    Ok(CalcOut::ok("上覆压力 p_ob", fmt_num(pob), "MPa", rows).with_tip(
        "正常压力地层中三种压力各自随深度线性增加；p_ob=(1−φ)p_s+φp_w 是油藏工程的压力结构基本关系。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "pressure-state",
            chapter: CH,
            title: "压力系数与压力状态判别",
            subtitle: "由实测地层压力与埋深计算同深度静水压力、压力系数、超压系数并判别压力状态。",
            duty: "动态分析 · 开发方案",
            formulas: &[
                r#"p_w = p_{air} + \rho_w\,g\,D \qquad \alpha = \frac{p_f}{p_w} \qquad \beta = \alpha - 1"#,
                r#"p_{air} = 0.101325\ \mathrm{MPa},\quad g = 9.8\ \mathrm{m/s^2}"#,
                r#"\rho_w\ \text{用}\ \mathrm{g/cm^3},\quad D\ \text{用}\ \mathrm{m}"#,
            ],
            notes: "压力系数 α 为实测地层压力与同深度静水压力之比：<0.8 异常低压、0.8–1.2 正常压力、>1.2 异常高压。异常高压油田需注意井控安全与弹性能量评价；超压系数 β 表示超出静水压力的比例。",
            fields: &[
                FieldSpec { key: "pf", label: "实测压力 p_f", unit: "MPa", default: "40" },
                FieldSpec { key: "D", label: "储层埋深 D", unit: "m", default: "3000" },
                FieldSpec { key: "rhow", label: "地层水密度", unit: "g/cm³", default: "1.0" },
            ],
            examples: &[ExamplePreset {
                title: "习题4.3 · 3000 m 油藏 40 MPa",
                source: "习题4.3",
                expect: "教材答案：p_w = 29.50 MPa，α = 1.3559（异常高压），β = 0.3559",
                pairs: &[("pf", "40"), ("D", "3000"), ("rhow", "1.0")],
            }],
            run: run_pressure_state,
        },
        ToolSpec {
            id: "geothermal",
            chapter: CH,
            title: "温深方程与地温梯度",
            subtitle: "由地表温度、地温梯度与深度预测地层温度，并判别地温梯度等级。",
            duty: "开发方案 · 数值模拟",
            formulas: &[
                r#"T = T_0 + G_T\,\frac{D}{1000}"#,
                r#"T_0\ \text{恒温带温度}\,(^\circ\mathrm{C}) \qquad G_T\ \text{地温梯度}\,(^\circ\mathrm{C/km}) \qquad D\ \text{深度}\,(\mathrm{m})"#,
            ],
            notes: "地温梯度分级：<25 ℃/km 异常低温，25–35 ℃/km 正常地温，>35 ℃/km 异常高温。温度是流体 PVT、黏度、烃类相态和热采评价的基础参数。",
            fields: &[
                FieldSpec { key: "T0", label: "地表温度 T0", unit: "℃", default: "26.8247" },
                FieldSpec { key: "GT", label: "地温梯度 G_T", unit: "℃/km", default: "19.2318" },
                FieldSpec { key: "D", label: "深度 D", unit: "m", default: "2800" },
            ],
            examples: &[ExamplePreset {
                title: "习题4.10 · 静温梯度资料分析",
                source: "习题4.10",
                expect: "教材答案：T0 = 26.82 ℃，G_T = 19.23 ℃/km（异常低温），油藏 2800 m 温度 80.67 ℃",
                pairs: &[("T0", "26.8247"), ("GT", "19.2318"), ("D", "2800")],
            }],
            run: run_geothermal,
        },
        ToolSpec {
            id: "overburden",
            chapter: CH,
            title: "上覆压力·骨架应力·流体压力",
            subtitle: "正常压力地层中由深度、孔隙度与密度计算上覆岩石压力、骨架应力与流体压力。",
            duty: "开发方案 · 数值模拟",
            formulas: &[
                r#"\begin{aligned} \rho_r &= (1-\varphi)\rho_s + \varphi\rho_w \\ p_w &= p_{air} + \rho_w g D \qquad p_s = p_{air} + \rho_s g D \end{aligned}"#,
                r#"p_{ob} = (1-\varphi)\,p_s + \varphi\,p_w = p_{air} + \rho_r\,g\,D"#,
            ],
            notes: "正常压力地层流体压力按静水柱计算；骨架应力由骨架颗粒自身重量产生；上覆压力按孔隙度加权平均。岩石压缩、有效应力与出砂/套管损坏评价都要用这三个压力。",
            fields: &[
                FieldSpec { key: "D", label: "深度 D", unit: "m", default: "3000" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.2" },
                FieldSpec { key: "rhow", label: "孔隙水密度", unit: "g/cm³", default: "1.0" },
                FieldSpec { key: "rhos", label: "骨架密度 ρs", unit: "g/cm³", default: "2.65" },
            ],
            examples: &[ExamplePreset {
                title: "习题4.1 · 3000 m 正常压力地层",
                source: "习题4.1",
                expect: "教材答案：ρr = 2.32 g/cm³，p_w = 29.50 MPa，p_s = 78.01 MPa，p_ob = 68.31 MPa",
                pairs: &[("D", "3000"), ("phi", "0.2"), ("rhow", "1.0"), ("rhos", "2.65")],
            }],
            run: run_overburden,
        },
    ]
}