//! 第 2 章 油气藏流体 计算器：天然气 Z/体积系数/密度/黏度；原油两相体积系数/收缩率/密度。

use crate::calc::ch02 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第2章 油气藏流体";

fn run_gas_pvt(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 5)?;
    let v = nums(raw, &["地层压力 p", "地层温度 T", "拟临界压力", "拟临界温度", "摩尔质量 Mg"])?;
    let (p, t, p_pc, t_pc, m_g) = (v[0], v[1], v[2], v[3], v[4]);
    if p_pc <= 0.0 || t_pc <= 0.0 {
        return Err("拟临界压力 p_pc 与拟临界温度 T_pc 必须大于 0".to_string());
    }
    let p_pr = p / p_pc;
    let t_pr = t / t_pc;
    let z = c::gas_z_factor(p_pr, t_pr)?;
    let bg = c::gas_fvf(p, t, z)?;
    let rho = c::gas_density(p, t, m_g, z)?;
    let rho_std = c::gas_density_std(m_g)?;
    let mu = c::gas_viscosity_lge(t, m_g, rho)?;
    let rows = vec![
        Row::new("拟对比压力 p_pr", fmt_num(p_pr), "无量纲").note("p/p_pc"),
        Row::new("拟对比温度 T_pr", fmt_num(t_pr), "无量纲").note("T/T_pc"),
        Row::new("天然气体积系数 Bg", fmt_num(bg), "m³/m³").note("式2.1.16"),
        Row::new("地层天然气密度 ρg", fmt_num(rho), "kg/m³").note("式2.1.8"),
        Row::new("标准状态密度 ρgs", fmt_num(rho_std), "kg/m³").note("式2.1.9"),
        Row::new("黏度估算 μg", fmt_num(mu), "mPa·s").note("LGE 经验式"),
    ];
    Ok(CalcOut::ok("偏差因子 Z", fmt_num(z), "无量纲", rows).with_tip(
        "Z 由 Standing-Katz 图版的 D-A-K 状态方程拟合求解（图版法，适用 T_pr 1.0–3.0、p_pr ≤ 30）；黏度为 Lee-Gonzalez-Eakin 课外补充相关式。",
    ))
}

fn run_oil_pvt(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 6)?;
    let v = nums(raw, &["体积系数 Bo", "原始气油比", "溶解气油比", "天然气 Bg", "地面油密度", "地面气密度"])?;
    let (b_o, r_si, r_s, b_g, rho_os, rho_gs) = (v[0], v[1], v[2], v[3], v[4], v[5]);
    let bt = c::oil_two_phase_fvf(b_o, r_si, r_s, b_g)?;
    let s = c::oil_shrinkage(b_o)?;
    let rho_o = c::oil_density(rho_os, rho_gs, r_s, b_o)?;
    let shrink_class = if b_o < 1.5 {
        "低收缩原油"
    } else if b_o <= 2.0 {
        "高收缩原油"
    } else {
        "挥发性原油"
    };
    let rows = vec![
        Row::new("两相体积系数 Bt", fmt_num(bt), "无量纲").note("式2.2.8"),
        Row::new("原油收缩率 s", fmt_num(s * 100.0), "%").note("式2.2.9"),
        Row::new("地层原油密度 ρo", fmt_num(rho_o), "g/cm³").note("式2.2.10"),
        Row::new("收缩性分类", shrink_class.to_string(), "").note("Bo 判据"),
    ];
    Ok(CalcOut::ok("两相体积系数 Bt", fmt_num(bt), "无量纲", rows).with_tip(
        "Bt = Bo + (Rsi − Rs)·Bg；ρgs 用 g/cm³（kg/m³ 除以 1000）。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "gas-pvt",
            chapter: CH,
            title: "天然气偏差因子与物性",
            subtitle: "由拟临界参数求拟对比参数，用 D-A-K 图版拟合解偏差因子 Z，并折算体积系数、密度与黏度。",
            duty: "储量评估 · 动态分析",
            formulas: &[
                r#"p_{pr} = \frac{p}{p_{pc}} \qquad T_{pr} = \frac{T}{T_{pc}}"#,
                r#"Z = f_{\mathrm{D-A-K}}(p_{pr},\,T_{pr})\quad\text{（Standing--Katz 图版拟合）}"#,
                r#"B_g = \frac{p_{sc}}{T_{sc}}\cdot\frac{Z\,T}{p} \qquad \rho_g = \frac{p\,M_g}{Z\,R\,T}"#,
            ],
            notes: "p、p_pc 单位 MPa，T、T_pc 单位 K，M_g 为天然气摩尔质量(kg/kmol)。拟临界参数由气体组成加权（表2.1.2）或由相对密度按图2.1.3 回归估算。D-A-K 为图版拟合式，与查图可差 1%–2%；T_pr<1 或 p_pr>30 不适用。",
            fields: &[
                FieldSpec { key: "p", label: "地层压力 p", unit: "MPa", default: "20" },
                FieldSpec { key: "T", label: "地层温度 T", unit: "K", default: "333" },
                FieldSpec { key: "ppc", label: "拟临界压力", unit: "MPa", default: "4.61574" },
                FieldSpec { key: "tpc", label: "拟临界温度", unit: "K", default: "198.411" },
                FieldSpec { key: "Mg", label: "摩尔质量 Mg", unit: "kg/kmol", default: "17.5323" },
            ],
            examples: &[
                ExamplePreset {
                    title: "表2.1.1 算例 · Z 与 Bg",
                    source: "正文表2.1.1（20 MPa，333 K）",
                    expect: "教材答案：Z = 0.8613（由组成得 p_pc=4.61574 MPa、T_pc=198.411 K）",
                    pairs: &[("p", "20"), ("T", "333"), ("ppc", "4.61574"), ("tpc", "198.411"), ("Mg", "17.5323")],
                },
                ExamplePreset {
                    title: "习题2.1/2.2 · 偏差因子与地层密度",
                    source: "习题2.1、2.2",
                    expect: "教材答案：Z = 0.9454，ρg = 194.6 kg/m³（30 MPa，353.15 K，Mg=18.0068）",
                    pairs: &[("p", "30"), ("T", "353.15"), ("ppc", "4.64"), ("tpc", "204.733"), ("Mg", "18.00678")],
                },
            ],
            run: run_gas_pvt,
        },
        ToolSpec {
            id: "oil-pvt",
            chapter: CH,
            title: "原油体积系数、收缩率与密度",
            subtitle: "两相体积系数、收缩率、地层原油密度与收缩性分类。",
            duty: "动态分析 · 开采特征",
            formulas: &[
                r#"B_t = B_o + (R_{si} - R_s)\,B_g \qquad s = \frac{B_{oi} - 1}{B_{oi}}"#,
                r#"\rho_o = \frac{\rho_{os} + \rho_{gs}\,R_s}{B_o}"#,
            ],
            notes: "Bo 为单相原油体积系数（地层体积/地面脱气体积）；Rsi、Rs 单位 m³/m³；Bg 为当前压力下天然气体积系数；ρos、ρgs 单位 g/cm³。收缩性分类：Bo<1.5 低收缩，1.5–2.0 高收缩，>2.0 挥发性原油。",
            fields: &[
                FieldSpec { key: "Bo", label: "体积系数 Bo", unit: "无量纲", default: "1.15" },
                FieldSpec { key: "Rsi", label: "原始气油比 Rsi", unit: "m³/m³", default: "80" },
                FieldSpec { key: "Rs", label: "溶解气油比 Rs", unit: "m³/m³", default: "40" },
                FieldSpec { key: "Bg", label: "天然气 Bg", unit: "m³/m³", default: "0.01" },
                FieldSpec { key: "rho_os", label: "地面油密度", unit: "g/cm³", default: "0.86" },
                FieldSpec { key: "rho_gs", label: "地面气密度", unit: "g/cm³", default: "0.00075" },
            ],
            examples: &[
                ExamplePreset {
                    title: "演示算例 · 两相体积系数",
                    source: "演示算例（自设数据）",
                    expect: "参考结果：Bt = 1.55",
                    pairs: &[("Bo", "1.15"), ("Rsi", "80"), ("Rs", "40"), ("Bg", "0.01"), ("rho_os", "0.86"), ("rho_gs", "0.00075")],
                },
                ExamplePreset {
                    title: "演示算例 · 收缩率与地层密度",
                    source: "演示算例（自设数据）",
                    expect: "参考结果：s = 25.93%，ρo = 0.7542 g/cm³（Bo=1.35, Rs=60, Bg≈0.01）",
                    pairs: &[("Bo", "1.35"), ("Rsi", "80"), ("Rs", "60"), ("Bg", "0.01"), ("rho_os", "0.86"), ("rho_gs", "0.00075")],
                },
            ],
            run: run_oil_pvt,
        },
    ]
}
