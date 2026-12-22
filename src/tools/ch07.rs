//! 第 7 章 油井试井 计算器：表皮与完善程度、指示曲线与无阻流量、Horner 压力恢复、导压系数与探测半径。

use crate::calc::ch07 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第7章 油井试井";

fn run_damage(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 8)?;
    let v = nums(raw, &["产量 q", "井底流压 pwf", "渗透率 k", "油层厚度 h", "原油黏度 μ", "供给半径 re", "井筒半径 rw", "表皮因子 s"])?;
    let d = c::well_damage(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])?;
    let rows = vec![
        Row::new("总压降 Δp = pe − pwf", fmt_num(d.dp), "MPa").note("Δp_f + Δp_s"),
        Row::new("地层（理想）压降 Δp_f", fmt_num(d.dp_f), "MPa").note("qμ/(2πkh)·ln(re/rw)"),
        Row::new("附加压降 Δp_s", fmt_num(d.dp_s), "MPa").note("qμ/(2πkh)·s"),
        Row::new("表皮因子 s", fmt_num(v[7]), "无量纲").note(">0 伤害，<0 超完善"),
        Row::new("流动效率 FE", fmt_num(d.fe * 100.0), "%").note("ln(re/rw)/[ln(re/rw)+s]"),
        Row::new("伤害系数 DF", fmt_num(d.df * 100.0), "%").note("1 − FE"),
        Row::new("折算井筒半径 r_we", fmt_num(d.r_we), "m").note("rw·e^(−s)"),
        Row::new("采油指数 J", fmt_num(d.j), "m³/(d·MPa)").note("q / Δp"),
        Row::new("完善程度评价", d.level.to_string(), "").note("s>10 严重；5~10 中等；0~5 轻度；0 完善；<0 超完善"),
        Row::new("推算原始地层压力 pe", fmt_num(d.pe), "MPa").note("pwf + Δp"),
    ];
    Ok(CalcOut::ok("流动效率 FE", fmt_num(d.fe * 100.0), "%", rows)
        .with_tip("表皮因子把井周污染/改善折算成附加压降；FE<0.5 提示严重伤害，可考虑酸化、压裂解堵。单位沿用教材例题（q m³/d、k mD、μ mPa·s、h m、p MPa）。"))
}

fn run_ipr(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 2)?;
    let q = list(&raw[0], "产量序列 q")?;
    let pwf = list(&raw[1], "流压序列 pwf")?;
    let f = c::ipr_fit(&q, &pwf)?;
    let rows = vec![
        Row::new("推算地层压力 pe", fmt_num(f.pe), "MPa").note("回归截距"),
        Row::new("采油指数 J", fmt_num(f.j), "t/(d·MPa)").note("斜率倒数 1/b"),
        Row::new("指示曲线斜率 b = 1/J", fmt_num(f.b), "MPa/(t/d)"),
        Row::new("相关系数 r²", fmt_num(f.r2), "无量纲"),
    ];
    Ok(CalcOut::ok("绝对无阻流量 q_AOF", fmt_num(f.q_aof), "t/d", rows)
        .with_tip("稳定试井指示曲线 pwf = pe − q/J 为直线时属达西流；若呈曲线应改用二项式或指数式（见第 8 章气井产能）。q_AOF 是井底流压为 0 时的理论极限产量，仅作产能对比。"))
}

fn run_horner(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 8)?;
    let v = nums(&raw[..6], &["产量 q", "原油黏度 μ", "有效厚度 h", "孔隙度 φ", "总压缩系数 ct", "等效生产时间 tp"])?;
    let dt = list(&raw[6], "关井时间序列 Δt")?;
    let pws = list(&raw[7], "恢复压力序列 p_ws")?;
    let f = c::horner_buildup(v[0], v[1], v[2], v[3], v[4], v[5], &dt, &pws)?;
    let rows = vec![
        Row::new("Horner 直线斜率 m", fmt_num(f.m), "MPa/对数周期").note("p_ws 对 ln[(tp+Δt)/Δt] 回归"),
        Row::new("推算原始地层压力 p*", fmt_num(f.p_star), "MPa").note("截距，Δt→∞ 时外推"),
        Row::new("拟合相关系数 r²", fmt_num(f.r2), "无量纲"),
        Row::new("流动系数 kh/μ", fmt_num(f.kh_over_mu), "mD·m/(mPa·s)").note("q/(4πm)"),
        Row::new("地层系数 kh", fmt_num(f.kh), "mD·m"),
        Row::new("有效渗透率 k", fmt_num(f.k), "mD").note("kh / h"),
        Row::new("导压系数 η", fmt_num(f.eta), "m²/ks").note("k/(μ·φ·c_t)"),
    ];
    Ok(CalcOut::ok("有效渗透率 k", fmt_num(f.k), "mD", rows)
        .with_tip("Horner 曲线取径向流直线段：Δt 太短受续流影响、太长受边界/邻井影响。斜率 m 与产量无关，可用于判断储层物性；p* 可近似原始地层压力。关井时间 Δt 与 tp 单位一致（例题用 ks）。"))
}

fn run_eta(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let v = nums(raw, &["渗透率 k", "原油黏度 μ", "孔隙度 φ", "总压缩系数 ct", "时间 t"])?;
    let (eta, r) = c::diffusivity_radius(v[0], v[1], v[2], v[3], v[4])?;
    let rows = vec![
        Row::new("导压系数 η", fmt_num(eta), "m²/ks").note("k/(μ·φ·c_t)"),
        Row::new("探测半径 r_inv", fmt_num(r), "m").note("r_inv = 2√(η·t)（式7.3.63）"),
        Row::new("达到 200 m 所需时间", fmt_num(200.0_f64.powi(2) / (4.0 * eta)), "ks"),
    ];
    Ok(CalcOut::ok("探测半径 r_inv", fmt_num(r), "m", rows)
        .with_tip("导压系数反映压力波在地层中扩散快慢；t 用 ks（1 天 = 86.4 ks）。探测半径决定试井能控制到多远，也是布井、判断断层响应的基础。"))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "well-damage",
            chapter: CH,
            title: "表皮因子与完善程度评价",
            subtitle: "由表皮因子计算附加压降、流动效率、伤害系数、折算井径与采油指数。",
            duty: "动态分析 · 开发方案 · 措施论证",
            formulas: &[
                r#"\Delta p_f = \frac{q\mu}{2\pi kh}\ln\frac{r_e}{r_w} \qquad \Delta p_s = \frac{q\mu}{2\pi kh}\,s \qquad \Delta p = \Delta p_f + \Delta p_s"#,
                r#"FE = \frac{\Delta p_f}{\Delta p} = \frac{\ln(r_e/r_w)}{\ln(r_e/r_w)+s} \qquad DF = 1 - FE"#,
                r#"r_{we} = r_w\,e^{-s} \qquad J = \frac{q}{\Delta p}"#,
            ],
            notes: "s>10 严重伤害；5≤s≤10 中等；0<s<5 轻度；s=0 完善井；s<0 超完善井（压裂/酸化后）。FE 越低，附加能耗越多，酸化压裂增产潜力越大。单位沿用教材例题（q m³/d、k mD、μ mPa·s、h m、p MPa）。",
            fields: &[
                FieldSpec { key: "q", label: "产量 q", unit: "m³/d", default: "1" },
                FieldSpec { key: "pwf", label: "井底流压 pwf", unit: "MPa", default: "20" },
                FieldSpec { key: "k", label: "渗透率 k", unit: "mD", default: "0.1" },
                FieldSpec { key: "h", label: "油层厚度 h", unit: "m", default: "20" },
                FieldSpec { key: "mu", label: "原油黏度 μ", unit: "mPa·s", default: "1" },
                FieldSpec { key: "re", label: "供给半径 re", unit: "m", default: "600" },
                FieldSpec { key: "rw", label: "井筒半径 rw", unit: "m", default: "0.1" },
                FieldSpec { key: "s", label: "表皮因子 s", unit: "无量纲", default: "3" },
            ],
            examples: &[ExamplePreset {
                title: "习题7-7 · 表皮因子与完善程度",
                source: "习题7-7",
                expect: "教材答案：pe=20.93 MPa，Δp_f=0.692，Δp_s=0.239，FE=74.36%，r_we=0.00498 m，J=1.074，轻度伤害",
                pairs: &[("q", "1"), ("pwf", "20"), ("k", "0.1"), ("h", "20"), ("mu", "1"), ("re", "600"), ("rw", "0.1"), ("s", "3")],
            }],
            run: run_damage,
        },
        ToolSpec {
            id: "ipr-stabilized",
            chapter: CH,
            title: "稳定试井指示曲线与无阻流量",
            subtitle: "多工作制度稳定试井数据线性回归 pwf = pe − q/J，求地层压力、采油指数与绝对无阻流量。",
            duty: "动态分析 · 产能评价",
            formulas: &[
                r#"p_{wf} = p_e - b\,q \qquad \left(b = \frac{1}{J}\right)"#,
                r#"q_{\mathrm{AOF}} = J\,p_e = \frac{p_e}{b}"#,
            ],
            notes: "至少 2 个（推荐 4 个以上）稳定工作制度点；r² 应接近 1，否则说明存在非达西流或数据未稳定。q_AOF 为流压降到 0 时的理论产量，仅用于井间产能对比，不代表实际可采产量。",
            fields: &[
                FieldSpec { key: "q", label: "产量序列 q", unit: "t/d 逗号分隔", default: "50, 70, 90, 110" },
                FieldSpec { key: "pwf", label: "流压序列 pwf", unit: "MPa 逗号分隔", default: "40, 39, 38, 37" },
            ],
            examples: &[ExamplePreset {
                title: "习题7-10 · 稳定试井指示曲线回归",
                source: "习题7-10",
                expect: "教材答案：pe=42.5 MPa，J=20 t/(d·MPa)，b=0.05，q_AOF=850 t/d",
                pairs: &[("q", "50, 70, 90, 110"), ("pwf", "40, 39, 38, 37")],
            }],
            run: run_ipr,
        },
        ToolSpec {
            id: "horner-buildup",
            chapter: CH,
            title: "Horner 压力恢复试井解释",
            subtitle: "对关井恢复压力与 Horner 时间做半对数回归，求斜率、外推压力、地层系数与渗透率。",
            duty: "动态分析 · 储层评价",
            formulas: &[
                r#"t_H = \frac{t_p + \Delta t}{\Delta t} \qquad p_{ws} = p^* - m\,\ln t_H"#,
                r#"\begin{aligned} &m = 0.0759\ \text{（示例）} \qquad \frac{kh}{\mu} = \frac{q}{4\pi m} \qquad k = \frac{kh}{h} \\ &\eta = \frac{k}{\mu\,\varphi\,c_t} \end{aligned}"#,
            ],
            notes: "取径向流直线段（Δt 过短受井筒续流/表皮影响，过长受边界影响）。tp 用等效生产时间 t_pe = Np/q。Δt 与 tp 单位一致（ks）。压力恢复曲线还可识别断层（斜率加倍）与边界。",
            fields: &[
                FieldSpec { key: "q", label: "产量 q", unit: "m³/d", default: "0.3267973856" },
                FieldSpec { key: "mu", label: "原油黏度 μ", unit: "mPa·s", default: "1" },
                FieldSpec { key: "h", label: "有效厚度 h", unit: "m", default: "6" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.15" },
                FieldSpec { key: "ct", label: "总压缩系数 c_t", unit: "MPa⁻¹", default: "0.001325" },
                FieldSpec { key: "tp", label: "等效生产时间 tp", unit: "ks", default: "388.8" },
                FieldSpec { key: "dt", label: "关井时间 Δt 序列", unit: "ks 逗号分隔", default: "7.2, 9.0, 10.8, 14.4, 21.6, 28.8, 36.0, 43.2" },
                FieldSpec { key: "pws", label: "恢复压力 p_ws 序列", unit: "MPa 逗号分隔", default: "33.45, 33.47, 33.49, 33.51, 33.54, 33.56, 33.57, 33.58" },
            ],
            examples: &[ExamplePreset {
                title: "习题7-17 · 压力恢复试井 Horner 解释",
                source: "习题7-17",
                expect: "教材答案：m=0.0759，p*=33.76 MPa，k=0.0571 mD，kh/μ=0.3425，η=287.25，r²=0.9927",
                pairs: &[("q", "0.3267973856"), ("mu", "1"), ("h", "6"), ("phi", "0.15"), ("ct", "0.001325"), ("tp", "388.8"), ("dt", "7.2, 9.0, 10.8, 14.4, 21.6, 28.8, 36.0, 43.2"), ("pws", "33.45, 33.47, 33.49, 33.51, 33.54, 33.56, 33.57, 33.58")],
            }],
            run: run_horner,
        },
        ToolSpec {
            id: "diffusivity-radius",
            chapter: CH,
            title: "导压系数与探测半径",
            subtitle: "由渗透率、黏度、孔隙度、总压缩系数求导压系数，及给定时间的探测半径。",
            duty: "动态分析 · 试井设计 · 井网部署",
            formulas: &[
                r#"\eta = \frac{k}{\mu\,\varphi\,c_t}"#,
                r#"r_{inv} = 2\sqrt{\eta\,t}\quad\text{（式7.3.63）} \qquad t_{200} = \frac{200^2}{4\eta}"#,
            ],
            notes: "t 用 ks（1 d = 86.4 ks）。导压系数越大压力传播越快、探测越远；低渗致密油藏 η 很小，需长时间试井才能探到边界，也是“注水见效慢”的根本原因。",
            fields: &[
                FieldSpec { key: "k", label: "渗透率 k", unit: "mD", default: "0.01" },
                FieldSpec { key: "mu", label: "原油黏度 μ", unit: "mPa·s", default: "1" },
                FieldSpec { key: "phi", label: "孔隙度 φ", unit: "小数", default: "0.15" },
                FieldSpec { key: "ct", label: "总压缩系数 c_t", unit: "MPa⁻¹", default: "0.001325" },
                FieldSpec { key: "t", label: "时间 t", unit: "ks", default: "86.4" },
            ],
            examples: &[ExamplePreset {
                title: "习题7-20 · 导压系数与探测半径",
                source: "习题7-20",
                expect: "教材答案：η=50.31，开井 1 d（86.4 ks）探测半径 r_inv=131.87 m；探测 200 m 需 198.75 ks",
                pairs: &[("k", "0.01"), ("mu", "1"), ("phi", "0.15"), ("ct", "0.001325"), ("t", "86.4")],
            }],
            run: run_eta,
        },
    ]
}