//! 第 5 章 气藏物质平衡 计算器：p/Z 指示曲线、定容气藏预测与采收率、视地质储量。

use crate::calc::ch05 as c;
use crate::model::{fmt_num, CalcOut, Row};
use crate::tools::{arity, list, nums, ExamplePreset, FieldSpec, ToolSpec};

const CH: &str = "第5章 气藏物质平衡";

fn run_indicator(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 2)?;
    let gp = list(&raw[0], "累产气量 Gp")?;
    let y = list(&raw[1], "线性化压力 pp")?;
    let f = c::fit_indicator(&gp, &y)?;
    let rows = vec![
        Row::new("截距 a = pi/Zi", fmt_num(f.a), "MPa").note("原始拟压力"),
        Row::new("斜率 b", fmt_num(f.b), "MPa/(10⁸m³)"),
        Row::new("相关系数 r²", fmt_num(f.r2), "无量纲"),
        Row::new("弹性产能指数 G/ppi", fmt_num(1.0 / f.b), "10⁸m³/MPa").note("斜率倒数"),
    ];
    Ok(CalcOut::ok("动态地质储量 G", fmt_num(f.g), "10⁸ m³", rows)
        .with_tip("定容气藏 p/Z 与 Gp 成直线，横轴截距 G = a/b；拟合直线段应取原始线性段且 r² 接近 1。"))
}

fn run_predict(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 7)?;
    let v = nums(raw, &["地质储量 G", "原始压力 pi", "原始偏差因子 Zi", "当前压力 p", "当前偏差因子 Z", "废弃压力 p_abd", "废弃偏差因子 Z_abd"])?;
    let (gp, gres, rec, er) = c::gas_volumetric_predict(v[0], v[1], v[2], v[3], v[4], v[5], v[6])?;
    let rows = vec![
        Row::new("目前累产气量 Gp", fmt_num(gp), "10⁸ m³").note("G[1−(p/Z)/(pi/Zi)]"),
        Row::new("剩余地质储量", fmt_num(gres), "10⁸ m³"),
        Row::new("目前采出程度", fmt_num(rec * 100.0), "%"),
        Row::new("废弃压力下采收率 ER", fmt_num(er * 100.0), "%").note("1−(p_abd/Z_abd)/(pi/Zi)"),
        Row::new("可采储量", fmt_num(v[0] * er), "10⁸ m³"),
    ];
    Ok(CalcOut::ok("目前累产气量 Gp", fmt_num(gp), "10⁸ m³", rows)
        .with_tip("定容气藏物质平衡：p/Z 与采出程度呈线性；该式不适用于明显水侵或异常高压未校正的气藏（封闭气藏改用 F 压力 pF）。"))
}

fn run_apparent(raw: &[String]) -> Result<CalcOut, String> {
    arity(raw, 9)?;
    let v = nums(raw, &["累产气量 Gp", "累产水量 Wp", "水体积系数 Bw", "当前压力 p", "当前偏差因子 Z", "原始压力 pi", "原始偏差因子 Zi", "地层温度 T", "容积压缩系数 cc"])?;
    let (ga, bg, bgi) = c::apparent_ogip(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8])?;
    let rows = vec![
        Row::new("当前天然气体积系数 Bg", fmt_num(bg), "m³/m³"),
        Row::new("原始天然气体积系数 Bgi", fmt_num(bgi), "m³/m³"),
        Row::new("视地质储量 Ga", fmt_num(ga), "10⁸ m³").note("式5.5.2"),
    ];
    Ok(CalcOut::ok("视地质储量 Ga", fmt_num(ga), "10⁸ m³", rows).with_tip(
        "水驱气藏视地质储量 Ga 随累产气量增大而偏离真实储量 G，偏离量可反算水侵量；水侵气藏 Ga > G。",
    ))
}

pub fn tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            id: "gas-indicator",
            chapter: CH,
            title: "p/Z 指示曲线求地质储量",
            subtitle: "对累产气量与线性化压力 p/Z 做最小二乘直线拟合，由横轴截距求动态地质储量。",
            duty: "储量评估 · 动态分析",
            formulas: &[
                r#"p_p = \frac{p}{Z}\quad\text{（教材「拟压力」，MPa）} \qquad p_p = a - b\,G_p"#,
                r#"G = \frac{a}{b} \qquad b = -\frac{\sum (G_p - \bar{G}_p)(y - \bar{y})}{\sum (G_p - \bar{G}_p)^2}"#,
            ],
            notes: "Gp 用 10⁸ m³、p/Z 用 MPa；p/Z 与 Gp 成直线是定容气藏的标志。封闭气藏用 pF=(p/Z)[1−c_c(pi−p)]，水驱气藏改用 H 压力且只取初始直线段。",
            fields: &[
                FieldSpec { key: "gp", label: "累产气量 Gp", unit: "10⁸m³ 逗号分隔", default: "0, 2.22, 4.65, 6.28, 9.88, 11.68" },
                FieldSpec { key: "y", label: "压力 p/Z", unit: "MPa 逗号分隔", default: "38.6972, 37.9340, 37.0980, 36.5455, 35.3158, 34.6957" },
            ],
            examples: &[ExamplePreset {
                title: "习题5.9 · 定容气藏 p/Z 指示曲线",
                source: "习题5.9",
                expect: "教材答案：a = 38.69 MPa，G = 113.04×10⁸ m³，r² = 0.999996",
                pairs: &[
                    ("gp", "0, 2.22, 4.65, 6.28, 9.88, 11.68"),
                    ("y", "38.6972, 37.9340, 37.0980, 36.5455, 35.3158, 34.6957"),
                ],
            }],
            run: run_indicator,
        },
        ToolSpec {
            id: "gas-predict",
            chapter: CH,
            title: "定容气藏物质平衡预测与采收率",
            subtitle: "给定当前地层压力预测累产气量、剩余储量与采出程度；给定废弃压力求采收率与可采储量。",
            duty: "产量预测 · 储量评估",
            formulas: &[
                r#"G_p = G\left[1 - \frac{p/Z}{p_i/Z_i}\right] \qquad G_{res} = G\,\frac{p/Z}{p_i/Z_i}"#,
                r#"E_R = 1 - \frac{p_{abd}/Z_{abd}}{p_i/Z_i}"#,
            ],
            notes: "适用于定容（封闭）气藏。异常高压气藏须把 p/Z 换成 F 压力 pF；有水侵时 p/Z 直线不再成立。废弃压力可由经验式（p_abn≈1.47×10⁻³D+…）或井口压力法确定，Z_abd 需由偏差因子图版取。",
            fields: &[
                FieldSpec { key: "G", label: "地质储量 G", unit: "10⁸ m³", default: "113.04473" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "42.18" },
                FieldSpec { key: "Zi", label: "原始 Z_i", unit: "无量纲", default: "1.09" },
                FieldSpec { key: "p", label: "当前压力 p", unit: "MPa", default: "25" },
                FieldSpec { key: "Z", label: "当前 Z", unit: "无量纲", default: "0.792638" },
                FieldSpec { key: "pabd", label: "废弃压力 p_abd", unit: "MPa", default: "5" },
                FieldSpec { key: "Zabd", label: "废弃 Z_abd", unit: "无量纲", default: "0.95" },
            ],
            examples: &[ExamplePreset {
                title: "习题5.9 · 定容气藏预测与采收率",
                source: "习题5.9",
                expect: "教材答案：p=25 MPa 时 Gp=20.90×10⁸ m³；废弃压力 5 MPa 时 ER=86.40%",
                pairs: &[("G", "113.04473"), ("pi", "42.18"), ("Zi", "1.09"), ("p", "25"), ("Z", "0.792638"), ("pabd", "5"), ("Zabd", "0.95")],
            }],
            run: run_predict,
        },
        ToolSpec {
            id: "gas-apparent",
            chapter: CH,
            title: "水驱气藏视地质储量 Ga",
            subtitle: "由累产气水、当前与原始压力及偏差因子、气藏容积压缩系数计算视地质储量。",
            duty: "储量评估 · 动态分析",
            formulas: &[
                r#"G_a = \frac{G_p B_g + W_p B_w}{B_g - B_{gi}\left[1 - c_c(p_i - p)\right]}"#,
                r#"B_g = \frac{p_{sc}}{T_{sc}}\cdot\frac{Z\,T}{p} \qquad c_c = \frac{c_p + S_{wc}\,c_w}{1 - S_{wc}}"#,
            ],
            notes: "Gp 用 10⁸ m³、Wp 用 10⁴ m³、压力 MPa、温度 K、cc 用 MPa⁻¹。水驱气藏 Ga 大于真实地质储量 G，差值对应水侵量 We = [Bg−Bgi(1−ccΔp)]·(Ga−G)（式5.5.4）；无水侵时 Ga=G。",
            fields: &[
                FieldSpec { key: "Gp", label: "累产气量 Gp", unit: "10⁸ m³", default: "50" },
                FieldSpec { key: "Wp", label: "累产水量 Wp", unit: "10⁴ m³", default: "20" },
                FieldSpec { key: "Bw", label: "水体积系数 Bw", unit: "无量纲", default: "1.05" },
                FieldSpec { key: "p", label: "当前压力 p", unit: "MPa", default: "43" },
                FieldSpec { key: "Z", label: "当前 Z", unit: "无量纲", default: "1.122" },
                FieldSpec { key: "pi", label: "原始压力 pi", unit: "MPa", default: "80" },
                FieldSpec { key: "Zi", label: "原始 Z_i", unit: "无量纲", default: "1.496" },
                FieldSpec { key: "T", label: "地层温度 T", unit: "K", default: "401.15" },
                FieldSpec { key: "cc", label: "容积压缩系数", unit: "MPa⁻¹", default: "0.00026666667" },
            ],
            examples: &[ExamplePreset {
                title: "习题5.10 · 水驱气藏视地质储量",
                source: "习题5.10",
                expect: "教材答案：Ga = 174.17×10⁸ m³（真实 G=100.04×10⁸ m³，反映明显水侵）",
                pairs: &[
                    ("Gp", "50"), ("Wp", "20"), ("Bw", "1.05"), ("p", "43"), ("Z", "1.122"),
                    ("pi", "80"), ("Zi", "1.496"), ("T", "401.15"), ("cc", "0.00026666667"),
                ],
            }],
            run: run_apparent,
        },
    ]
}