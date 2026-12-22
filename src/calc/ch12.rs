//! 第 12 章 开发指标与技术经济：井网几何与井距、最佳井网密度、采油速度/稳产期/开采年限、
//! 两段式开发指标预测、自然/综合递减率、附录 A 一元线性回归。

use super::ch05::linfit;
use super::{nonneg, positive};

/// 井网密度 S（口/km²）→ 井距 d（m）：正方形 d = 1000/√S；三角形（正三角形）d = 1000·√[2/(√3·S)]。
pub fn well_spacing(s_density: f64) -> Result<(f64, f64, f64, f64), String> {
    positive(s_density, "井网密度 S")?;
    let d_sq = 1000.0 / s_density.sqrt();
    let d_tri = 1000.0 * (2.0 / (3.0_f64.sqrt() * s_density)).sqrt();
    let a_sq = 1.0e6 / s_density;
    let a_tri = 3.0_f64.sqrt() / 2.0 * d_tri * d_tri;
    Ok((d_sq, d_tri, a_sq, a_tri))
}

pub struct OptDensity {
    pub s_opt: f64,
    pub n_opt: f64,
    pub n1_opt: f64,
    pub d_sq: f64,
    pub d_tri: f64,
    pub er_opt: f64,
    pub m_max: f64,
    pub n_el: f64,
    pub s_el: f64,
    pub d_el_sq: f64,
}

/// 最佳井网密度（谢尔卡乔夫—经济利润法）：
/// 采收率 E_R = E_d·e^(−B/S)；利润 M(S) = N·E_d·e^(−B/S)·(P − C) − A·S·F；
/// 令 u = B/S，极值条件 u²·e^(−u) = K，K = A·F·B/[N·E_d·(P − C)]（存在内部极大值需 K ≤ 4/e²）；
/// S_opt = B/u，n_opt = A·S_opt，单井控制储量 N1 = (N/A)/S_opt，井距 d = 1000/√S_opt；
/// 经济极限井数 n_el = N·E_R,opt·(P − C)/F，经济极限井网密度 S_el = n_el/A。
/// 单位：N 用 t，A 用 km²，P、C 用 元/t，F 用 元/口，S 用 口/km²。
pub fn optimum_well_density(n: f64, a: f64, ed: f64, b: f64, p: f64, c: f64, f: f64) -> Result<OptDensity, String> {
    positive(n, "地质储量 N")?;
    positive(a, "含油面积 A")?;
    positive(ed, "驱油效率/最终采收率 Ed")?;
    positive(b, "井网指数 B")?;
    positive(f, "单井投资 F")?;
    if p <= c {
        return Err("税后油价 P 必须大于采油成本 C，否则无盈利可能".to_string());
    }
    let k = a * f * b / (n * ed * (p - c));
    let kmax = 4.0 / std::f64::consts::E.powi(2);
    if k > kmax * (1.0 + 1e-12) {
        return Err(format!("K={:.4} > 4/e²={:.4}：当前油价/成本下利润曲线无内部极大值，开发不盈利", k, kmax));
    }
    let u = if (k - kmax).abs() <= kmax * 1e-12 {
        2.0
    } else {
        let (mut lo, mut hi) = (0.0_f64, 2.0_f64);
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if mid * mid * (-mid).exp() - k < 0.0 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let s_opt = b / u;
    let n_opt = a * s_opt;
    let n1_opt = (n / a) / s_opt;
    let d_sq = 1000.0 / s_opt.sqrt();
    let d_tri = 1000.0 * (2.0 / (3.0_f64.sqrt() * s_opt)).sqrt();
    let er_opt = ed * (-b / s_opt).exp();
    let m_max = n * er_opt * (p - c) - a * s_opt * f;
    let n_el = n * er_opt * (p - c) / f;
    let s_el = n_el / a;
    Ok(OptDensity { s_opt, n_opt, n1_opt, d_sq, d_tri, er_opt, m_max, n_el, s_el, d_el_sq: 1000.0 / s_el.sqrt() })
}

/// 采油速度、稳产期与开采年限：
/// v = Q_o/N（小数，×100 为 %）；稳产期 T_s = N·R_o/Q（稳产期采出程度 R_o）；开采年限 T = E_R/v。
pub fn rate_life(n: f64, qo: f64, ro_stable: f64, er: f64) -> Result<(f64, f64, f64), String> {
    positive(n, "地质储量 N")?;
    positive(qo, "年产油量 Q_o")?;
    positive(ro_stable, "稳产期采出程度 R_o")?;
    positive(er, "最终采收率 E_R")?;
    let v = qo / n;
    let t_stable = n * ro_stable / qo;
    let t_life = er / v;
    Ok((v, t_stable, t_life))
}

/// 两段式开发指标预测：稳产段年产油 q0 = v_peak·N 保持到 T_s = R_o,稳定/v_peak；
/// 之后按指数递减 q = q0·e^(−D(t−T_s))，Np = q0·T_s + q0/D·(1 − e^(−D(t−T_s)))。
pub fn two_stage_forecast(n: f64, v_peak: f64, ro_stable: f64, d: f64, t: f64) -> Result<(f64, f64, f64, f64), String> {
    positive(n, "地质储量 N")?;
    positive(v_peak, "稳产期采油速度 v_peak")?;
    nonneg(ro_stable, "稳产期采出程度 R_o")?;
    positive(t, "预测时间 t")?;
    if d < 0.0 {
        return Err("递减率 D 不能为负".to_string());
    }
    let ts = ro_stable / v_peak;
    let q0 = v_peak * n;
    let (q, np) = if t <= ts {
        (q0, q0 * t)
    } else if d == 0.0 {
        (q0, q0 * t)
    } else {
        let dt = t - ts;
        (q0 * (-d * dt).exp(), q0 * ts + q0 / d * (1.0 - (-d * dt).exp()))
    };
    Ok((ts, q, np, np / n))
}

/// 自然递减率与综合递减率：D_nat = 1 − q_老井/(q_上期·天数比)；
/// D_comp = 1 − q_全部井/(q_上期·天数比)。
pub fn decline_rates(q_prev: f64, q_curr_old: f64, q_curr_total: f64, day_ratio: f64) -> Result<(f64, f64), String> {
    positive(q_prev, "上期日产 q_prev")?;
    positive(day_ratio, "天数比")?;
    nonneg(q_curr_old, "本期老井日产")?;
    nonneg(q_curr_total, "本期全部井日产")?;
    Ok((1.0 - q_curr_old / (q_prev * day_ratio), 1.0 - q_curr_total / (q_prev * day_ratio)))
}

pub struct Regression {
    pub a: f64,
    pub b: f64,
    pub r: f64,
    pub r2: f64,
    pub q_res: f64,
}

/// 附录 A 一元线性回归：y = a + b·x；相关系数 r、决定系数 r²、残差平方和 Q。
pub fn linear_regression(x: &[f64], y: &[f64]) -> Result<Regression, String> {
    if x.len() != y.len() || x.len() < 2 {
        return Err("x 与 y 序列长度必须一致且不少于 2 点".to_string());
    }
    let (a, b, r2) = linfit(x, y)?;
    let n = x.len() as f64;
    let my = y.iter().sum::<f64>() / n;
    let sst: f64 = y.iter().map(|v| (v - my).powi(2)).sum();
    let q_res = sst * (1.0 - r2).max(0.0);
    let r = if b >= 0.0 { r2.sqrt() } else { -r2.sqrt() };
    Ok(Regression { a, b, r, r2, q_res })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_ex12_8() {
        let (sq, tri, _, _) = well_spacing(4.0).unwrap();
        assert!((sq - 500.0).abs() < 1e-6);
        assert!((tri - 537.285).abs() < 0.01, "d_tri={}", tri);
    }

    #[test]
    fn optimum_ex12_19() {
        let o = optimum_well_density(63_750_000.0, 20.0, 0.65, 1.5, 1000.0, 200.0, 39_000_000.0).unwrap();
        assert!((o.s_opt - 7.1939).abs() < 0.01, "S_opt={}", o.s_opt);
        assert!((o.n_opt - 143.8774).abs() < 0.1, "n_opt={}", o.n_opt);
        assert!((o.n1_opt - 443085.63).abs() < 2.0, "N1opt={}", o.n1_opt);
        assert!((o.d_sq - 372.8368).abs() < 0.1, "d_sq={}", o.d_sq);
        assert!((o.er_opt - 0.527665).abs() < 1e-4, "ER={}", o.er_opt);
        assert!((o.m_max - 21_299_693_522.72).abs() < 1e4, "M={}", o.m_max);
        assert!((o.n_el - 690.0234).abs() < 0.1, "n_el={}", o.n_el);
        assert!((o.s_el - 34.5012).abs() < 0.01, "S_el={}", o.s_el);
    }

    #[test]
    fn rate_life_and_forecast() {
        let (v, ts, tl) = rate_life(63_750_000.0, 1_275_000.0, 0.25, 0.5).unwrap();
        assert!((v - 0.02).abs() < 1e-9);
        assert!((ts - 12.5).abs() < 1e-6);
        assert!((tl - 25.0).abs() < 1e-6);
        let (ts2, q, np, rec) = two_stage_forecast(63_750_000.0, 0.02, 0.25, 0.1, 20.0).unwrap();
        assert!((ts2 - 12.5).abs() < 1e-6);
        assert!((q - 602267.35).abs() < 1.0, "q={}", q);
        assert!((np - 22_664_826.45).abs() < 5.0, "Np={}", np);
        assert!((rec - 0.355527).abs() < 1e-4, "rec={}", rec);
    }

    #[test]
    fn regression_appA() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let y = [2.1, 4.0, 6.2, 7.9, 10.1, 12.0];
        let r = linear_regression(&x, &y).unwrap();
        assert!((r.a - 0.1).abs() < 1e-3, "a={}", r.a);
        assert!((r.b - 1.9857).abs() < 1e-3, "b={}", r.b);
        assert!((r.r - 0.999628).abs() < 1e-4, "r={}", r.r);
        assert!((r.q_res - 0.051429).abs() < 1e-3, "Q={}", r.q_res);
    }
}