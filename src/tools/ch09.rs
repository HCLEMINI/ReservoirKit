//! 第 9 章 产量递减规律 计算器：递减诊断与拟合、指数/直线递减预测、Arps 统一递减、翁氏模型。

use crate::calc::ch09 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第9章 产量递减";

fn run_fit(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 2)?;
    let t = list(&raw[0], "时间序列 t")?;
    let q = list(&raw[1], "产量序列 q")?;
    let e = c::exp_fit(&t, &q)?;
    let l = c::linear_fit(&t, &q)?;
    let mut rows = vec![
        Row::new("指数递减初始产量 q0", fmt_num(e.q0), "产量单位").note("ln q = ln q0 − D·t"),
        Row::new("指数递减率 D", fmt_num(e.d), "1/时间单位"),
        Row::new("指数拟合 r²", fmt_num(e.r2), "无量纲"),
        Row::new("直线递减截距 a", fmt_num(l.a), "产量单位").note("q = a − b·t"),
        Row::new("直线递减斜率 b", fmt_num(l.b), "产量单位/时间"),
        Row::new("直线拟合 r²", fmt_num(l.r2), "无量纲"),
    ];
    if t.len() >= 3 {
        let (n, k, r2n) = c::diagnose_n(&t, &q)?;
        let kind = if n < -0.15 {
            "直线/加速递减型（n<0）"
        } else if n < 0.15 {
            "指数递减型（n≈0）"
        } else if n < 0.85 {
            "双曲递减型（0<n<1）"
        } else if n <= 1.15 {
            "调和递减型（n≈1）"
        } else {
            "n>1（递减偏快，慎用 Arps）"
        };
        rows.push(Row::new("递减指数诊断 n", fmt_num(n), "无量纲").note("ln D_i ~ ln q 回归斜率"));
        rows.push(Row::new("诊断系数 K", fmt_num(k), "—").note("D = K·q^n"));
        rows.push(Row::new("诊断回归 r²", fmt_num(r2n), "无量纲"));
        rows.push(Row::new("递减类型判定", kind.to_string(), ""));
    }
    Ok(CalcOut::ok("指数递减率 D", fmt_num(e.d), "1/时间单位", rows).with_tip(
        "先用递减指数 n 判断类型：n≈0 指数递减、0<n<1 双曲递减、n≈1 调和递减、n<0 直线递减。指数递减公式最简单、最常用；选错类型会让可采储量预测偏差很大。",
    ))
}

fn run_exp_forecast(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 6)?;
    let v = nums(raw, &["当前产量 q_r", "递减率 D", "经济极限产量 q_el", "当前时刻 t_r", "已产油量 N_pr", "时间折算系数"])?;
    let f = c::exp_forecast(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let rows = vec![
        Row::new("废弃时间 Δt_abn", fmt_num(f.dt_abn), "时间单位").note("ln(q_r/q_el)/D"),
        Row::new("废弃时刻 t_abn", fmt_num(f.t_abn), "时间单位").note("t_r + Δt_abn"),
        Row::new("剩余可采储量 N_RR", fmt_num(f.n_rr), "10⁴ t").note("DPY·(q_r − q_el)/D"),
        Row::new("技术可采储量 N_Rt", fmt_num(f.n_rt), "10⁴ t").note("N_pr + DPY·q_r/D（q_el→0）"),
        Row::new("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t").note("N_pr + N_RR"),
    ];
    Ok(CalcOut::ok("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t", rows)
        .with_tip("指数递减时 q~t 在半对数坐标上为直线，单位产量递减率恒定。DPY（时间折算系数）：时间以年计取 1，以天计取 365。"))
}

fn run_linear_forecast(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 6)?;
    let v = nums(raw, &["当前产量 q_r", "递减率 D_r", "经济极限产量 q_el", "当前时刻 t_r", "已产油量 N_pr", "时间折算系数"])?;
    let f = c::linear_forecast(v[0], v[1], v[2], v[3], v[4], v[5])?;
    let rows = vec![
        Row::new("废弃时间 Δt_abn", fmt_num(f.dt_abn), "时间单位").note("(q_r − q_el)/(q_r·D_r)"),
        Row::new("废弃时刻 t_abn", fmt_num(f.t_abn), "时间单位"),
        Row::new("剩余可采储量 N_RR", fmt_num(f.n_rr), "10⁴ t").note("DPY·(q_r² − q_el²)/(2·q_r·D_r)"),
        Row::new("技术可采储量 N_Rt", fmt_num(f.n_rt), "10⁴ t").note("N_pr + DPY·q_r/(2D_r)"),
        Row::new("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t").note("N_pr + N_RR"),
    ];
    Ok(CalcOut::ok("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t", rows)
        .with_tip("直线递减产量 q 随时间等量下降（q=a−bt），递减率 D=q'/(−q) 逐年增大。习题9.2 的产量按天计，故 DPY=365。"))
}

fn run_unified(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 7)?;
    let v = nums(raw, &["当前产量 q_r", "递减率 D_r", "递减指数 n", "经济极限产量 q_el", "已产油量 N_pr", "时间折算系数", "预测时间 Δt"])?;
    let f = c::unified_forecast(v[0], v[1], v[2], v[3], v[4], v[5], v[6])?;
    let rows = vec![
        Row::new("预测时刻产量 q(Δt)", fmt_num(f.q_dt), "10⁴ t/a").note("q_r[1+n·D_r·Δt]^(−1/n)"),
        Row::new("废弃时间 Δt_abn", fmt_num(f.t_abn), "时间单位").note("[(q_r/q_el)^n − 1]/(n·D_r)"),
        Row::new("剩余可采储量 N_RR", fmt_num(f.n_rr), "10⁴ t"),
        Row::new("技术可采储量 N_Rt", fmt_num(f.n_rt), "10⁴ t").note("n<1 时 q_el→0 的极限"),
        Row::new("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t").note("N_pr + N_RR"),
    ];
    Ok(CalcOut::ok("最终可采储量 N_R", fmt_num(f.n_r), "10⁴ t", rows).with_tip(
        "统一递减方程（Arps 通式）：n=0 指数递减、n=1 调和递减、0<n<1 双曲递减。n 越大递减越慢、后期产量拖尾越长；n>1 在物理上少见，慎用。",
    ))
}

fn run_linear_fit(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 2)?;
    let t = list(&raw[0], "时间序列 t")?;
    let q = list(&raw[1], "产量序列 q")?;
    let l = c::linear_fit(&t, &q)?;
    let last = *t.last().unwrap_or(&0.0);
    let q_now = l.a - l.b * last;
    if q_now <= 0.0 {
        return Err("直线递减外推到末点产量 ≤ 0，请检查数据".to_string());
    }
    let d_r = l.b / q_now;
    let rows = vec![
        Row::new("直线递减截距 a", fmt_num(l.a), "产量单位").note("q = a − b·t"),
        Row::new("直线递减斜率 b", fmt_num(l.b), "产量单位/时间"),
        Row::new("拟合相关系数 r²", fmt_num(l.r2), "无量纲"),
        Row::new("末点时刻 t", fmt_num(last), "时间单位"),
        Row::new("末点产量 q_r = a − b·t", fmt_num(q_now), "产量单位"),
        Row::new("末点瞬时递减率 D_r = b/q_r", fmt_num(d_r), "1/时间单位"),
    ];
    Ok(CalcOut::ok("末点瞬时递减率 D_r", fmt_num(d_r), "1/时间单位", rows).with_tip(
        "直线递减在普通坐标 q~t 上是直线，单位时间产量下降量恒定（b），而递减率 D=b/q 随产量下降逐年增大。求得的 q_r、D_r 可直接填入「直线递减预测与可采储量」工具。",
    ))
}

fn run_weng(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 3)?;
    let v = nums(raw, &["参数 a", "参数 b", "参数 c"])?;
    let (t_max, q_max, n_r) = c::weng(v[0], v[1], v[2])?;
    let rows = vec![
        Row::new("峰值时间 t_max", fmt_num(t_max), "时间单位").note("b/c"),
        Row::new("峰值产量 Q_max", fmt_num(q_max), "产量单位").note("a·(b/(c·e))^b"),
        Row::new("最终可采储量 N_R", fmt_num(n_r), "产量·时间单位").note("a·Γ(b+1)/c^(b+1)"),
    ];
    Ok(CalcOut::ok("最终可采储量 N_R", fmt_num(n_r), "产量·时间单位", rows).with_tip(
        "翁氏模型 Q = a·t^b·e^(−c·t) 描述从投产→上产→峰值→递减的完整生命周期，适合新区/新井产量预测；Logistic 模型年累计产量呈 S 形，N_p = N_R/(1+b·e^(−c·t))，峰值产量 N_R·c/4 出现在 t=ln(b)/c。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "decline-fit",
            chapter: CH,
            title: "递减诊断与指数 / 直线拟合",
            subtitle: "由生产历史 t~q 序列回归指数与直线递减参数，并诊断递减指数 n 判断递减类型。",
            duty: "动态分析 · 产量预测 · 开发规划",
            formulas: &[
                r#"\text{指数递减：}\ \ln q = \ln q_0 - D\,t \quad\text{（半对数坐标呈直线）}"#,
                r#"\begin{aligned} &\text{直线递减：}\ q = a - b\,t \\ &\text{诊断：}\ D = K\,q^n,\quad n\ \text{为}\ \ln D_i \sim \ln\sqrt{q_{i-1}q_i}\ \text{的回归斜率} \end{aligned}"#,
            ],
            notes: "生产时间序列 t 与产量 q 一一对应（单位自洽，如 t 为月/年、q 为 10⁴t/a）。选递减阶段数据：应剔除关井、措施、新井投产等异常点；诊断指数需要至少 3 个点。",
            fields: &[
                FieldSpec { key: "t", label: "时间序列 t", unit: "逗号分隔", default: "4, 5, 6, 7, 8, 9, 10" },
                FieldSpec { key: "q", label: "产量序列 q", unit: "10⁴t/a 逗号分隔", default: "15.97, 13.78, 11.89, 10.26, 8.85, 7.64, 6.59" },
            ],
            examples: &[ExamplePreset {
                title: "习题9.1 · 指数递减诊断与拟合",
                source: "习题9.1",
                expect: "教材答案：D=0.1475，q0=28.81，r²≈1.0000；诊断指数 n≈0（指数递减）",
                pairs: &[("t", "4, 5, 6, 7, 8, 9, 10"), ("q", "15.97, 13.78, 11.89, 10.26, 8.85, 7.64, 6.59")],
            }],
            run: run_fit,
        },
        ToolSpec {
            id: "decline-fit-linear",
            chapter: CH,
            title: "直线递减诊断与参数拟合",
            subtitle: "由生产历史 t~q 序列回归直线递减 q = a − b·t，给出截距、斜率与末点瞬时递减率。",
            duty: "动态分析 · 产量预测",
            formulas: &[
                r#"q = a - b\,t \qquad D_r = \frac{b}{q_r}"#,
                r#"N_R = N_{pr} + \frac{\mathrm{DPY}\,(q_r^2 - q_{el}^2)}{2\,q_r\,D_r}"#,
            ],
            notes: "直线递减产量在普通坐标 q~t 上为直线。习题9.2 产量按天计，填入「直线递减预测与可采储量」时时间折算系数取 365。",
            fields: &[
                FieldSpec { key: "t", label: "时间序列 t", unit: "d 逗号分隔", default: "3, 4, 5, 6, 7, 8, 9, 10" },
                FieldSpec { key: "q", label: "产量序列 q", unit: "t/d 逗号分隔", default: "18.1, 17.01, 15.99, 14.95, 14.05, 12.98, 12.01, 10.97" },
            ],
            examples: &[ExamplePreset {
                title: "习题9.2 · 直线递减诊断与拟合",
                source: "习题9.2",
                expect: "教材答案：a=21.07，b=1.01，r²=0.9997；t=10 时 q=10.97 t/d，D_r=0.09205 d⁻¹",
                pairs: &[("t", "3, 4, 5, 6, 7, 8, 9, 10"), ("q", "18.1, 17.01, 15.99, 14.95, 14.05, 12.98, 12.01, 10.97")],
            }],
            run: run_linear_fit,
        },
        ToolSpec {
            id: "exp-forecast",
            chapter: CH,
            title: "指数递减预测与可采储量",
            subtitle: "由当前产量、递减率与经济极限产量预测废弃时间、最终可采储量与剩余可采储量。",
            duty: "产量预测 · 储量评估 · 开发规划",
            formulas: &[
                r#"q = q_r\,e^{-D\,\Delta t} \qquad \Delta t_{\mathrm{abn}} = \frac{\ln(q_r/q_{el})}{D}"#,
                r#"N_R = N_{pr} + \frac{\mathrm{DPY}\,(q_r - q_{el})}{D} \qquad N_{Rt} = N_{pr} + \frac{\mathrm{DPY}\,q_r}{D}"#,
            ],
            notes: "DPY（时间折算系数）：q 为 10⁴t/a 时取 1、为 t/d 时取 365，使 N 与 q 的量纲对应。q_el 由经济极限（操作成本+税费=收入）确定，也可用经济极限公式 q_el=C_t/P 估算。",
            fields: &[
                FieldSpec { key: "qr", label: "当前产量 q_r", unit: "10⁴t/a", default: "6.590544" },
                FieldSpec { key: "d", label: "递减率 D", unit: "1/a", default: "0.14751419" },
                FieldSpec { key: "qel", label: "经济极限产量 q_el", unit: "10⁴t/a", default: "1" },
                FieldSpec { key: "tr", label: "当前时刻 t_r", unit: "a", default: "10" },
                FieldSpec { key: "npr", label: "已产油量 N_pr", unit: "10⁴t", default: "342.29" },
                FieldSpec { key: "dpy", label: "时间折算系数 DPY", unit: "—", default: "1" },
            ],
            examples: &[ExamplePreset {
                title: "习题9.1 · 指数递减废弃时间与可采储量",
                source: "习题9.1",
                expect: "教材答案：Δt_abn=12.78 a，N_R=380.19×10⁴t，N_Rt=386.97×10⁴t，剩余可采 37.90×10⁴t",
                pairs: &[("qr", "6.590544"), ("d", "0.14751419"), ("qel", "1"), ("tr", "10"), ("npr", "342.29"), ("dpy", "1")],
            }],
            run: run_exp_forecast,
        },
        ToolSpec {
            id: "linear-forecast",
            chapter: CH,
            title: "直线递减预测与可采储量",
            subtitle: "由当前产量与递减率预测直线递减的废弃时间、最终可采储量与剩余可采储量。",
            duty: "产量预测 · 储量评估",
            formulas: &[
                r#"\Delta t_{\mathrm{abn}} = \frac{q_r - q_{el}}{q_r D_r}"#,
                r#"N_R = N_{pr} + \frac{\mathrm{DPY}\,(q_r^2 - q_{el}^2)}{2\,q_r\,D_r}"#,
            ],
            notes: "D_r 为当前时刻的瞬时递减率（D_r = b/q_r）。时间以天计时 DPY=365。",
            fields: &[
                FieldSpec { key: "qr", label: "当前产量 q_r", unit: "t/d", default: "10.9725" },
                FieldSpec { key: "dr", label: "递减率 D_r", unit: "1/d", default: "0.0920483" },
                FieldSpec { key: "qel", label: "经济极限产量 q_el", unit: "t/d", default: "1" },
                FieldSpec { key: "tr", label: "当前时刻 t_r", unit: "d", default: "10" },
                FieldSpec { key: "npr", label: "已产油量 N_pr", unit: "t", default: "155695.35" },
                FieldSpec { key: "dpy", label: "时间折算系数 DPY", unit: "—", default: "365" },
            ],
            examples: &[ExamplePreset {
                title: "习题9.2 · 直线递减关井时间与最终产油量",
                source: "习题9.2",
                expect: "教材答案：Δt_abn=9.87 d，t_abn=19.87 d，N_R=177269.3 t，剩余可采 21574 t",
                pairs: &[("qr", "10.9725"), ("dr", "0.0920483"), ("qel", "1"), ("tr", "10"), ("npr", "155695.35"), ("dpy", "365")],
            }],
            run: run_linear_forecast,
        },
        ToolSpec {
            id: "unified-decline",
            chapter: CH,
            title: "Arps 统一递减方程预测（指数 / 双曲 / 调和）",
            subtitle: "给定递减指数 n 用统一递减方程（Arps 通式）预测产量、废弃时间与最终可采储量。",
            duty: "产量预测 · 开发规划 · 方案指标预测",
            formulas: &[
                r#"q(\Delta t) = q_r\left[1 + n\,D_r\,\Delta t\right]^{-1/n}"#,
                r#"\begin{aligned} &\Delta t_{\mathrm{abn}} = \frac{(q_r/q_{el})^n - 1}{n\,D_r} \\ &\Delta N_R = \frac{\mathrm{DPY}\,q_r}{(n-1)D_r}\left[\left(\frac{q_r}{q_{el}}\right)^{n-1} - 1\right] \end{aligned}"#,
                r#"\begin{aligned} &n = 0\text{：指数}\ \left(e^{-D\Delta t}\right);\qquad n = 1\text{：调和}\ \left(\frac{1}{1+D\Delta t}\right);\\ &0<n<1\text{：双曲} \end{aligned}"#,
            ],
            notes: "统一递减方程是第 9 章的核心公式，一次写出指数、调和、双曲三种递减。n<1 时技术可采储量 N_Rt = N_pr + DPY·q_r/[(1−n)D_r]（q_el→0）；n≥1 时理论上 q→0 需无限长时间，技术可采按经济极限计算。",
            fields: &[
                FieldSpec { key: "qr", label: "当前产量 q_r", unit: "10⁴t/a", default: "6.590544" },
                FieldSpec { key: "dr", label: "递减率 D_r", unit: "1/a", default: "0.14751419" },
                FieldSpec { key: "n", label: "递减指数 n", unit: "0指数/1调和", default: "0" },
                FieldSpec { key: "qel", label: "经济极限产量 q_el", unit: "10⁴t/a", default: "1" },
                FieldSpec { key: "npr", label: "已产油量 N_pr", unit: "10⁴t", default: "342.29" },
                FieldSpec { key: "dpy", label: "时间折算系数 DPY", unit: "—", default: "1" },
                FieldSpec { key: "dt", label: "预测时间 Δt", unit: "a", default: "5" },
            ],
            examples: &[ExamplePreset {
                title: "习题9.1（统一式 n=0 复核）· 指数递减",
                source: "习题9.1",
                expect: "教材答案：n=0 退化为指数递减，D=0.1475 时 Δt_abn=12.78 a，N_R=380.19×10⁴t；预测 5 a 后产量 q=3.15×10⁴t/a",
                pairs: &[("qr", "6.590544"), ("dr", "0.14751419"), ("n", "0"), ("qel", "1"), ("npr", "342.29"), ("dpy", "1"), ("dt", "5")],
            }],
            run: run_unified,
        },
        ToolSpec {
            id: "weng-model",
            chapter: CH,
            title: "翁氏模型（全程产量曲线）",
            subtitle: "由翁氏模型参数 a、b、c 计算峰值时间、峰值产量与最终可采储量。",
            duty: "产量预测 · 开发规划 · 新区产能评价",
            formulas: &[
                r#"Q(t) = a\,t^b\,e^{-c\,t}"#,
                r#"t_{\max} = \frac{b}{c} \qquad Q_{\max} = a\left(\frac{b}{c\,e}\right)^b \qquad N_R = \frac{a\,\Gamma(b+1)}{c^{b+1}}"#,
            ],
            notes: "翁氏模型（翁文波）能描述上产—峰值—递减全过程，区别于 Arps 只描述递减段。参数由生产历史非线性拟合求取（b>0，c>0；b≤−1 时积分发散不适用）。本工具预置为演示算例（a=100、b=1、c=0.1：t_max=10，Q_max=367.9，N_R=10000）。",
            fields: &[
                FieldSpec { key: "a", label: "参数 a", unit: "—", default: "100" },
                FieldSpec { key: "b", label: "参数 b", unit: "—", default: "1" },
                FieldSpec { key: "c", label: "参数 c", unit: "1/时间", default: "0.1" },
            ],
            examples: &[ExamplePreset {
                title: "演示算例（自设）· 翁氏模型峰值与可采储量",
                source: "演示算例",
                expect: "自设参数 a=100、b=1、c=0.1：t_max=10，Q_max=367.88，N_R=10000（a/b/c 为演示值，非教材习题）",
                pairs: &[("a", "100"), ("b", "1"), ("c", "0.1")],
            }],
            run: run_weng,
        },
    ]
}