//! 第 12 章 开发指标与技术经济 计算器：井距、最佳井网密度、采油速度/稳产期/开采年限、
//! 两段式开发指标预测、自然/综合递减率、附录 A 一元线性回归。

use crate::calc::ch12 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第12章 开发指标与技术经济";
const CH_A: &str = "附录A 回归分析";

fn run_spacing(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 1)?;
    let s = nums(raw, &["井网密度 S"])?[0];
    let (d_sq, d_tri, a_sq, a_tri) = c::well_spacing(s)?;
    let rows = vec![
        Row::new("井网密度 S", fmt_num(s), "口/km²"),
        Row::new("正方形井网井距 d_sq = 1000/√S", fmt_num(d_sq), "m").note("单井控制面积 A1 = d²"),
        Row::new("三角形井网井距 d_tri = 1000√[2/(√3·S)]", fmt_num(d_tri), "m").note("单井控制面积 A1 = (√3/2)d²"),
        Row::new("正方形单井控制面积", fmt_num(a_sq / 1e4), "10⁴ m²"),
        Row::new("三角形单井控制面积", fmt_num(a_tri / 1e4), "10⁴ m²"),
        Row::new("三角形井排距 b = (√3/2)d", fmt_num(3.0_f64.sqrt() / 2.0 * d_tri), "m"),
    ];
    Ok(CalcOut::ok("正方形井距 d_sq", fmt_num(d_sq), "m", rows).with_tip(
        "井网密度 S（口/km²）与井距：正方形 d=1000/√S；正三角形 d=1000√[2/(√3·S)]。三角形井网在相同井距下控制面积更小（密度更大），但波及更均匀。",
    ))
}

fn run_optimum(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 7)?;
    let v = nums(raw, &["地质储量 N", "含油面积 A", "最终采收率 Ed", "井网指数 B", "税后油价 P", "采油成本 C", "单井投资 F"])?;
    // 界面输入：N 用 10⁴t、F 用 万元/口 → 换算为 t、元
    let n_t = v[0] * 1e4;
    let f_yuan = v[6] * 1e4;
    let o = c::optimum_well_density(n_t, v[1], v[2], v[3], v[4], v[5], f_yuan)?;
    let rows = vec![
        Row::new("最佳井网密度 S_opt", fmt_num(o.s_opt), "口/km²").note("u²e^(−u)=K, S=B/u"),
        Row::new("最佳总井数 n_opt = A·S_opt", fmt_num(o.n_opt), "口"),
        Row::new("最佳单井控制地质储量 N1_opt", fmt_num(o.n1_opt), "t").note("(N/A)/S_opt"),
        Row::new("最佳经济采收率 E_R,opt = Ed·e^(−B/S)", fmt_num(o.er_opt * 100.0), "%"),
        Row::new("最大利润 M_max", fmt_num(o.m_max / 1e8), "亿元").note("N·E_R·(P−C) − A·S·F"),
        Row::new("最佳正方形井距", fmt_num(o.d_sq), "m"),
        Row::new("最佳三角形井距", fmt_num(o.d_tri), "m"),
        Row::new("经济极限井数 n_el", fmt_num(o.n_el), "口").note("N·E_R·(P−C)/F，利润=0"),
        Row::new("经济极限井网密度 S_el", fmt_num(o.s_el), "口/km²"),
        Row::new("经济极限正方形井距", fmt_num(o.d_el_sq), "m"),
    ];
    Ok(CalcOut::ok("最佳井网密度 S_opt", fmt_num(o.s_opt), "口/km²", rows).with_tip(
        "谢尔卡乔夫公式 E_R = E_d·e^(−B/S)：井网越密采收率越高，但单井投资越大。对利润 M(S)=N·E_d·e^(−B/S)·(P−C) − A·S·F 求导得 u²e^(−u)=K（u=B/S），K 超过 4/e² 时利润曲线无极大值，说明该油价/成本下经济不可行。输入：N 用 10⁴t，F 用 万元/口，P、C 用 元/t，A 用 km²。",
    ))
}

fn run_rate_life(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 4)?;
    let v = nums(raw, &["地质储量 N", "年产油量 Q_o", "稳产期采出程度 R_o", "最终采收率 E_R"])?;
    let (vv, ts, tl) = c::rate_life(v[0] * 1e4, v[1] * 1e4, v[2], v[3])?;
    let rows = vec![
        Row::new("采油速度 v = Q_o/N", fmt_num(vv * 100.0), "%"),
        Row::new("稳产期 T_s = N·R_o/Q_o", fmt_num(ts), "a"),
        Row::new("稳产期累计产油", fmt_num(v[0] * v[2]), "10⁴t"),
        Row::new("开采年限 T = E_R/v", fmt_num(tl), "a"),
        Row::new("可采储量 N·E_R", fmt_num(v[0] * v[3]), "10⁴t"),
    ];
    Ok(CalcOut::ok("采油速度 v", fmt_num(vv * 100.0), "%", rows).with_tip(
        "采油速度 v=年产油/地质储量，是开发方案的核心指标（通常要求 1%~2% 以上）。稳产期 T_s=N·R_o/Q_o 取决于稳产期采出程度 R_o；开采年限 T=E_R/v 为采出全部可采储量所需时间。N、Q_o 用 10⁴t（或 10⁴t/a）。",
    ))
}

fn run_two_stage(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let v = nums(raw, &["地质储量 N", "稳产期采油速度 v_peak", "稳产期采出程度 R_o", "递减率 D", "预测时间 t"])?;
    let (ts, q, np, rec) = c::two_stage_forecast(v[0] * 1e4, v[1], v[2], v[3], v[4])?;
    let rows = vec![
        Row::new("稳产期 T_s = R_o/v_peak", fmt_num(ts), "a"),
        Row::new("稳产期年产油 q0 = v_peak·N", fmt_num(v[1] * v[0]), "10⁴ t/a"),
        Row::new("预测时刻年产油 q(t)", fmt_num(q / 1e4), "10⁴ t/a").note("t>T_s 后 q=q0·e^(−D(t−T_s))"),
        Row::new("预测时刻累计产油 Np", fmt_num(np / 1e4), "10⁴ t"),
        Row::new("预测时刻采出程度 Np/N", fmt_num(rec * 100.0), "%"),
    ];
    Ok(CalcOut::ok("预测时刻年产油 q(t)", fmt_num(q / 1e4), "10⁴ t/a", rows).with_tip(
        "两段式开发指标预测：稳产段按稳产期采油速度 v_peak 保持年产油 q0=v_peak·N 到 T_s=R_o/v_peak；递减段按指数递减（第 9 章）预测年产油与累计产油。N 用 10⁴t，v_peak 用小数（2% 填 0.02），D 用 1/a。",
    ))
}

fn run_decline_raw(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 4)?;
    let v = nums(raw, &["上期日产 q_prev", "本期老井日产", "本期全部井日产", "天数比"])?;
    let (dn, dc) = c::decline_rates(v[0], v[1], v[2], v[3])?;
    let rows = vec![
        Row::new("自然递减率 D_nat", fmt_num(dn * 100.0), "%").note("1 − 老井日产/(上期日产×天数比)"),
        Row::new("综合递减率 D_comp", fmt_num(dc * 100.0), "%").note("1 − 全部井日产/(上期日产×天数比)"),
        Row::new("措施/新井弥补产量", fmt_num((v[2] - v[1]) / (v[0] * v[3]) * 100.0), "百分点").note("D_nat − D_comp"),
        Row::new("老井月(y)自然递减规律", "D_comp < D_nat：新井与措施产油量弥补了部分递减".to_string(), ""),
    ];
    Ok(CalcOut::ok("自然递减率 D_nat", fmt_num(dn * 100.0), "%", rows).with_tip(
        "矿场口径：自然递减率只看老井（不含新井与措施），反映老井产量的自然下降；综合递减率看全部井，两者之差即新井/措施弥补的产量。天数比用于对齐采油天数（如 30/31）。",
    ))
}

fn run_regression(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 2)?;
    let x = list(&raw[0], "自变量序列 x")?;
    let y = list(&raw[1], "因变量序列 y")?;
    let r = c::linear_regression(&x, &y)?;
    let rows = vec![
        Row::new("回归截距 a", fmt_num(r.a), "—").note("ŷ = a + b·x"),
        Row::new("回归斜率 b", fmt_num(r.b), "—"),
        Row::new("相关系数 r", fmt_num(r.r), "无量纲").note("|r| 越接近 1 线性越强"),
        Row::new("决定系数 r²", fmt_num(r.r2), "无量纲"),
        Row::new("残差平方和 Q", fmt_num(r.q_res), "—").note("Σ(y−ŷ)²"),
        Row::new("数据点数 n", format!("{}", x.len()), "个"),
    ];
    Ok(CalcOut::ok("回归斜率 b", fmt_num(r.b), "—", rows).with_tip(
        "附录 A 一元线性回归：最小二乘法求 a、b，相关系数 r 判断线性相关强弱（|r| 越接近 1 越好），残差平方和 Q 越小拟合越精确。油藏工程中指示曲线、Horner 直线、递减拟合、水驱曲线都以此为基础。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "well-spacing",
            chapter: CH,
            title: "井网密度与井距（正方形 / 三角形）",
            subtitle: "由井网密度换算正方形、正三角形井网的井距、单井控制面积与井排距。",
            duty: "开发方案 · 井网部署",
            formulas: &[
                r#"\text{正方形：}\ d = \frac{1000}{\sqrt{S}} \qquad A_1 = d^2"#,
                r#"\text{正三角形：}\ d = 1000\sqrt{\frac{2}{\sqrt{3}\,S}} \qquad A_1 = \frac{\sqrt{3}}{2}d^2 \qquad b = \frac{\sqrt{3}}{2}d"#,
            ],
            notes: "S 用 口/km²，d 用 m。注采井网注采井数比 m=(i−3)/2：四点 m=0.5、五点 m=1、七点 m=2、九点 m=3（i 为井网点数，习题12-9）。",
            fields: &[FieldSpec { key: "s", label: "井网密度 S", unit: "口/km²", default: "4" }],
            examples: &[ExamplePreset {
                title: "习题12-8（S=4 口/km² 演示）· 井距公式",
                source: "习题12-8",
                expect: "教材答案：S=4 口/km² 时，正方形井距 d=500 m；三角形井距 d=537.29 m",
                pairs: &[("s", "4")],
            }],
            run: run_spacing,
        },
        ToolSpec {
            id: "optimum-density",
            chapter: CH,
            title: "最佳井网密度与经济极限井网",
            subtitle: "谢尔卡乔夫公式结合经济利润最大化，求最佳井网密度、最佳井数、经济采收率、最大利润与经济极限井数。",
            duty: "开发方案 · 调整方案 · 产量规划 · 技术经济评价",
            formulas: &[
                r#"E_R = E_d\,e^{-B/S} \qquad M(S) = N\,E_R\,(P - C) - A\,S\,F"#,
                r#"\begin{aligned} &\text{极值条件：}\ u^2 e^{-u} = K = \frac{A F B}{N E_d (P - C)} \\ &S_{\mathrm{opt}} = \frac{B}{u}\qquad (K \le 4/e^2) \end{aligned}"#,
                r#"\begin{aligned} &n_{\mathrm{opt}} = A\,S_{\mathrm{opt}} \qquad N_{1,\mathrm{opt}} = \frac{N/A}{S_{\mathrm{opt}}} \\ &d_{sq} = \frac{1000}{\sqrt{S_{\mathrm{opt}}}} \qquad n_{el} = \frac{N\,E_{R,\mathrm{opt}}\,(P-C)}{F} \end{aligned}"#,
            ],
            notes: "输入单位：N 用 10⁴t、A 用 km²、F 用 万元/口、P 与 C 用 元/t，Ed 为小数。K>4/e² 时利润无内部极大值，提示当前油价/成本下经济不可行（应减少投资或提高油价）。",
            fields: &[
                FieldSpec { key: "n", label: "地质储量 N", unit: "10⁴t", default: "6375" },
                FieldSpec { key: "a", label: "含油面积 A", unit: "km²", default: "20" },
                FieldSpec { key: "ed", label: "驱油效率/最终采收率 Ed", unit: "小数", default: "0.65" },
                FieldSpec { key: "b", label: "井网指数 B", unit: "口/km²", default: "1.5" },
                FieldSpec { key: "p", label: "税后油价 P", unit: "元/t", default: "1000" },
                FieldSpec { key: "c", label: "采油成本 C", unit: "元/t", default: "200" },
                FieldSpec { key: "f", label: "单井投资 F", unit: "万元/口", default: "3900" },
            ],
            examples: &[ExamplePreset {
                title: "习题12-19 · 最佳井网密度、最佳井数、经济极限井数",
                source: "习题12-19",
                expect: "教材答案：S_opt=7.19 口/km²，n_opt=143.9 口，N1_opt=44.31×10⁴t，ER_opt=52.77%，M_max=213.0 亿元，d_sq=372.8 m；经济极限 n_el=690 口，S_el=34.5 口/km²",
                pairs: &[("n", "6375"), ("a", "20"), ("ed", "0.65"), ("b", "1.5"), ("p", "1000"), ("c", "200"), ("f", "3900")],
            }],
            run: run_optimum,
        },
        ToolSpec {
            id: "rate-life",
            chapter: CH,
            title: "采油速度、稳产期与开采年限",
            subtitle: "由地质储量、年产油量、稳产期采出程度与最终采收率计算采油速度、稳产期和开采年限。",
            duty: "开发方案 · 产量规划 · 开发指标预测",
            formulas: &[
                r#"v = \frac{Q_o}{N} \qquad T_s = \frac{N\,R_o}{Q_o} \qquad T = \frac{E_R}{v}"#,
            ],
            notes: "N、Q_o 用 10⁴t 或 10⁴t/a（比值不变）；R_o、E_R 为小数。采油速度是油田开发水平的首要指标，稳产期和开采年限决定开发方案的时间尺度。",
            fields: &[
                FieldSpec { key: "n", label: "地质储量 N", unit: "10⁴t", default: "6375" },
                FieldSpec { key: "qo", label: "年产油量 Q_o", unit: "10⁴t/a", default: "127.5" },
                FieldSpec { key: "ro", label: "稳产期采出程度 R_o", unit: "小数", default: "0.25" },
                FieldSpec { key: "er", label: "最终采收率 E_R", unit: "小数", default: "0.5" },
            ],
            examples: &[ExamplePreset {
                title: "自设算例（教材式12.6.1–12.6.3）· 采油速度/稳产期/开采年限",
                source: "自设算例",
                expect: "自设数据：N=6375×10⁴t，Q=127.5×10⁴t/a → v=2.0%，T_s=12.5 a，E_R=50% 时开采年限 T=25 a（数值为演示，非教材习题）",
                pairs: &[("n", "6375"), ("qo", "127.5"), ("ro", "0.25"), ("er", "0.5")],
            }],
            run: run_rate_life,
        },
        ToolSpec {
            id: "two-stage-forecast",
            chapter: CH,
            title: "两段式开发指标预测（稳产 + 指数递减）",
            subtitle: "稳产期按 v_peak 稳产，之后按指数递减：预测任意时刻的年产油量、累计产油量与采出程度。",
            duty: "开发方案 · 产量规划 · 开发指标预测",
            formulas: &[
                r#"T_s = \frac{R_{o,\text{稳}}}{v_{peak}} \qquad q_0 = v_{peak}\,N \qquad (t \le T_s:\ q = q_0,\ N_p = q_0 t)"#,
                r#"t > T_s:\quad q = q_0\,e^{-D(t - T_s)} \qquad N_p = q_0 T_s + \frac{q_0}{D}\left(1 - e^{-D(t - T_s)}\right)"#,
            ],
            notes: "N 用 10⁴t，v_peak 用小数，D 用 1/a，t 用 a。这是开发方案指标预测的最简模型；实际方案还会叠加递减类型（双曲）、新井接替与调整措施。",
            fields: &[
                FieldSpec { key: "n", label: "地质储量 N", unit: "10⁴t", default: "6375" },
                FieldSpec { key: "vpeak", label: "稳产期采油速度 v_peak", unit: "小数", default: "0.02" },
                FieldSpec { key: "ro", label: "稳产期采出程度 R_o", unit: "小数", default: "0.25" },
                FieldSpec { key: "d", label: "递减率 D", unit: "1/a", default: "0.1" },
                FieldSpec { key: "t", label: "预测时间 t", unit: "a", default: "20" },
            ],
            examples: &[ExamplePreset {
                title: "自设算例（教材式12.6.1/9.1.1/9.4.10）· 两段式开发指标预测",
                source: "自设算例",
                expect: "自设数据：T_s=12.5 a，t=20 a 时 q=60.23×10⁴t/a，Np=2266.5×10⁴t，采出程度 35.55%（数值为演示，非教材习题）",
                pairs: &[("n", "6375"), ("vpeak", "0.02"), ("ro", "0.25"), ("d", "0.1"), ("t", "20")],
            }],
            run: run_two_stage,
        },
        ToolSpec {
            id: "decline-rates",
            chapter: CH,
            title: "自然递减率与综合递减率",
            subtitle: "由矿场日产数据计算自然递减率（老井）与综合递减率（全部井），以及新井/措施弥补产量。",
            duty: "动态分析 · 产量规划 · 开发管理",
            formulas: &[
                r#"D_{nat} = 1 - \frac{q_{\text{老井}}}{q_{\text{上期}}\cdot\text{天数比}} \qquad D_{comp} = 1 - \frac{q_{\text{全部井}}}{q_{\text{上期}}\cdot\text{天数比}}"#,
            ],
            notes: "矿场口径：自然递减率剔除新井与措施产量，反映老井自然下降；综合递减率含全部井。若 D_comp < D_nat，说明新井/措施弥补了部分递减。天数比=本期采油天数/上期采油天数。",
            fields: &[
                FieldSpec { key: "qprev", label: "上期日产 q_prev", unit: "t/d", default: "120" },
                FieldSpec { key: "qold", label: "本期老井日产", unit: "t/d", default: "108" },
                FieldSpec { key: "qall", label: "本期全部井日产", unit: "t/d", default: "114" },
                FieldSpec { key: "dr", label: "天数比", unit: "—", default: "1" },
            ],
            examples: &[ExamplePreset {
                title: "自设算例（第十二章第八节递减曲线）· 自然/综合递减率",
                source: "自设算例",
                expect: "自设数据：上期 120 t/d、本期老井 108 t/d、全部井 114 t/d → D_nat=10%，D_comp=5%（数值为演示）",
                pairs: &[("qprev", "120"), ("qold", "108"), ("qall", "114"), ("dr", "1")],
            }],
            run: run_decline_raw,
        },
        ToolSpec {
            id: "appendix-regression",
            chapter: CH_A,
            title: "一元线性回归与相关系数",
            subtitle: "附录 A：最小二乘拟合 y = a + b·x，给出截距、斜率、相关系数 r、决定系数 r² 与残差平方和。",
            duty: "科研项目专题 · 动态分析 · 通用数据处理",
            formulas: &[
                r#"b = \frac{\sum(x-\bar{x})(y-\bar{y})}{\sum(x-\bar{x})^2} \qquad a = \bar{y} - b\,\bar{x}"#,
                r#"r = \frac{\sum(x-\bar{x})(y-\bar{y})}{\sqrt{\sum(x-\bar{x})^2\,\sum(y-\bar{y})^2}} \qquad Q = \sum(y - a - b\,x)^2"#,
            ],
            notes: "附录 A 是全书回归类方法的基础：指示曲线、Horner 直线、递减拟合、甲型水驱曲线都是先把关系线性化再用本工具。|r| 越接近 1 线性越强；r>0 表示正相关，r<0 表示负相关。",
            fields: &[
                FieldSpec { key: "x", label: "自变量 x 序列", unit: "逗号分隔", default: "1, 2, 3, 4, 5, 6" },
                FieldSpec { key: "y", label: "因变量 y 序列", unit: "逗号分隔", default: "2.1, 4.0, 6.2, 7.9, 10.1, 12.0" },
            ],
            examples: &[ExamplePreset {
                title: "附录A 算例A-1（自设数据）· 一元线性回归",
                source: "附录A 算例",
                expect: "该组自设数据的回归结果：a=0.10，b=1.9857，r=0.99963，r²=0.99926，Q=0.05143（非教材习题答案）",
                pairs: &[("x", "1, 2, 3, 4, 5, 6"), ("y", "2.1, 4.0, 6.2, 7.9, 10.1, 12.0")],
            }],
            run: run_regression,
        },
    ]
}