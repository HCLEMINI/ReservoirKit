//! 第 8 章 气井试井 计算器：二项式 / 指数式产能方程与绝对无阻流量。

use crate::calc::ch08 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第8章 气井试井";

fn run_deliverability(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let q = list(&raw[0], "产气量序列 q")?;
    let pwf = list(&raw[1], "井底流压序列 pwf")?;
    let pe = nums(&raw[2..3], &["地层压力 pe"])?[0];
    let bin = c::binomial_fit(&q, &pwf, pe)?;
    let ex = c::exponential_fit(&q, &pwf, pe)?;
    let rows = vec![
        Row::new("二项式系数 a", fmt_num(bin.a), "MPa²/(10⁴m³/d)").note("层流项 (pe²−pwf²)/q = a + b·q"),
        Row::new("二项式系数 b", fmt_num(bin.b), "MPa²/(10⁴m³/d)²").note("惯性/紊流项"),
        Row::new("二项式拟合 r²", fmt_num(bin.r2), "无量纲"),
        Row::new("二项式无阻流量 q_AOF", fmt_num(bin.q_aof), "10⁴ m³/d").note("[−a+√(a²+4b·pe²)]/(2b)"),
        Row::new("指数式系数 C", fmt_num(ex.c), "(10⁴m³/d)/MPa^2n").note("q = C·(pe²−pwf²)^n"),
        Row::new("指数式指数 n", fmt_num(ex.n), "无量纲").note("0.5~1，越接近 1 越接近达西流"),
        Row::new("指数式拟合 r²", fmt_num(ex.r2), "无量纲"),
        Row::new("指数式无阻流量 q_AOF", fmt_num(ex.q_aof), "10⁴ m³/d").note("C·(pe²)^n"),
    ];
    Ok(CalcOut::ok("二项式无阻流量 q_AOF", fmt_num(bin.q_aof), "10⁴ m³/d", rows).with_tip(
        "气井产能方程用压力平方形式：(pe²−pwf²) 与 q 关联。二项式由层流+惯性紊流两项组成，理论严谨；指数式是经验式。两种方法算出的 q_AOF 常有差异，需对比 r² 与数据范围后选用。q 用 10⁴ m³/d、压力 MPa。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![ToolSpec {
        id: "gas-deliverability",
        chapter: CH,
        title: "气井二项式 / 指数式产能方程与无阻流量",
        subtitle: "由多工作制度试井（q、pwf、pe）同时拟合二项式与指数式产能方程，求各自无阻流量。",
        duty: "动态分析 · 产能评价 · 开发方案",
        formulas: &[
                r#"\frac{p_e^2 - p_{wf}^2}{q} = a + b\,q \qquad q_{\mathrm{AOF}} = \frac{-a + \sqrt{a^2 + 4b\,p_e^2}}{2b}"#,
                r#"q = C\,(p_e^2 - p_{wf}^2)^n \qquad q_{\mathrm{AOF}} = C\,(p_e^2)^n"#,
            ],
        notes: "至少 4 个稳定工作制度点；压力单位 MPa、产量 10⁴ m³/d。低渗气藏需先做压力恢复求 p_e；非达西流强时 b 较大、n 接近 0.5。未考虑拟压力时，高压气藏应用拟压力形式（见第 8 章拟压力法）。",
        fields: &[
            FieldSpec { key: "q", label: "产气量序列 q", unit: "10⁴m³/d 逗号分隔", default: "12.14, 26.22, 44.01, 57.1" },
            FieldSpec { key: "pwf", label: "井底流压序列 pwf", unit: "MPa 逗号分隔", default: "2.78, 2.72, 2.61, 2.5" },
            FieldSpec { key: "pe", label: "地层压力 pe", unit: "MPa", default: "2.81" },
        ],
        examples: &[ExamplePreset {
            title: "习题8-8 · 气井产能方程与绝对无阻流量",
            source: "习题8-8",
            expect: "教材答案：二项式 a=0.009992，b=0.0003319，q_AOF=139.93；指数式 C=41.33，n=0.6797，q_AOF=168.37（10⁴m³/d）",
            pairs: &[("q", "12.14, 26.22, 44.01, 57.1"), ("pwf", "2.78, 2.72, 2.61, 2.5"), ("pe", "2.81")],
        }],
        run: run_deliverability,
    }]
}