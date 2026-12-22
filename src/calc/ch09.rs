//! 第 9 章 产量递减规律：指数/直线递减拟合、Arps 统一递减预测、翁氏模型。
//!
//! 统一递减方程：q = q_r·[1 + n·D_r·(t−t_r)]^(−1/n)。
//! n=0→指数递减，n=1→调和递减，0<n<1→双曲递减；直线递减 q=q_r[1−D_r(t−t_r)] 单独处理。

use super::ch05::linfit;
use super::{nonneg, positive};

pub struct ExpFit {
    pub d: f64,
    pub q0: f64,
    pub r2: f64,
}

/// 指数递减诊断与参数拟合：ln q = ln q0 − D·t（最小二乘）。
pub fn exp_fit(t: &[f64], q: &[f64]) -> Result<ExpFit, String> {
    if t.len() != q.len() || t.len() < 2 {
        return Err("t 与 q 序列长度必须一致且不少于 2 点".to_string());
    }
    let mut ys = Vec::with_capacity(q.len());
    for &v in q {
        positive(v, "产量 q")?;
        ys.push(v.ln());
    }
    let (a, slope, r2) = linfit(t, &ys)?;
    let d = -slope;
    if d <= 0.0 {
        return Err("回归斜率非负，数据不呈递减趋势".to_string());
    }
    Ok(ExpFit { d, q0: a.exp(), r2 })
}

/// 递减指数诊断（Arps 递减指数 n）：由相邻点 D_i = −ln(q_i/q_{i−1})/Δt，
/// 对 ln D_i ~ ln(√(q_{i−1}·q_i)) 线性回归，斜率即 n。
/// n≈0→指数递减，0<n<1→双曲递减，n≈1→调和递减，n<0→直线/加速递减。
pub fn diagnose_n(t: &[f64], q: &[f64]) -> Result<(f64, f64, f64), String> {
    if t.len() != q.len() || t.len() < 3 {
        return Err("诊断递减指数需要 t 与 q 等长且不少于 3 点".to_string());
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for i in 1..t.len() {
        let dt = t[i] - t[i - 1];
        positive(dt, "时间间隔 Δt")?;
        positive(q[i - 1], "产量 q")?;
        positive(q[i], "产量 q")?;
        let d_i = -(q[i] / q[i - 1]).ln() / dt;
        if d_i > 0.0 {
            xs.push((q[i - 1] * q[i]).sqrt().ln());
            ys.push(d_i.ln());
        }
    }
    if xs.len() < 2 {
        return Err("有效递减区间不足 2 个，无法诊断递减指数".to_string());
    }
    let (a, n, r2) = linfit(&xs, &ys)?;
    Ok((n, a.exp(), r2))
}

pub struct LinearFit {
    pub a: f64,
    pub b: f64,
    pub r2: f64,
}

/// 直线递减诊断与参数拟合：q = a − b·t（最小二乘）。
pub fn linear_fit(t: &[f64], q: &[f64]) -> Result<LinearFit, String> {
    if t.len() != q.len() || t.len() < 2 {
        return Err("t 与 q 序列长度必须一致且不少于 2 点".to_string());
    }
    for &v in q {
        positive(v, "产量 q")?;
    }
    let (a, slope, r2) = linfit(t, q)?;
    let b = -slope;
    if b <= 0.0 {
        return Err("回归斜率非负，数据不呈递减趋势".to_string());
    }
    Ok(LinearFit { a, b, r2 })
}

pub struct ExpForecast {
    pub dt_abn: f64,
    pub t_abn: f64,
    pub n_r: f64,
    pub n_rr: f64,
    pub n_rt: f64,
}

/// 指数递减预测（式 9.x）：q = q_r·e^(−D·Δt)；Δt_abn = ln(q_r/q_el)/D；
/// N_R = N_pr + DPY·(q_r − q_el)/D；剩余可采 = DPY·(q_r − q_el)/D；技术可采 = DPY·q_r/D。
/// days_per_year：1 表示时间单位为年，365 表示时间单位为天。
pub fn exp_forecast(q_r: f64, d: f64, q_el: f64, t_r: f64, n_pr: f64, dpy: f64) -> Result<ExpForecast, String> {
    positive(q_r, "当前产量 q_r")?;
    positive(d, "递减率 D")?;
    positive(q_el, "经济极限产量 q_el")?;
    nonneg(n_pr, "已产油量 N_pr")?;
    positive(dpy, "时间折算系数")?;
    if q_el >= q_r {
        return Err("经济极限产量 q_el 必须小于当前产量 q_r".to_string());
    }
    let dt_abn = (q_r / q_el).ln() / d;
    let n_rr = dpy * (q_r - q_el) / d;
    Ok(ExpForecast { dt_abn, t_abn: t_r + dt_abn, n_r: n_pr + n_rr, n_rr, n_rt: n_pr + dpy * q_r / d })
}

pub struct LinearForecast {
    pub dt_abn: f64,
    pub t_abn: f64,
    pub n_r: f64,
    pub n_rr: f64,
    pub n_rt: f64,
}

/// 直线递减预测（式 9.x）：Δt_abn = (q_r − q_el)/(q_r·D_r)；
/// N_R = N_pr + DPY·(q_r² − q_el²)/(2·q_r·D_r)。
pub fn linear_forecast(q_r: f64, d_r: f64, q_el: f64, t_r: f64, n_pr: f64, dpy: f64) -> Result<LinearForecast, String> {
    positive(q_r, "当前产量 q_r")?;
    positive(d_r, "递减率 D_r")?;
    positive(q_el, "经济极限产量 q_el")?;
    nonneg(n_pr, "已产油量 N_pr")?;
    positive(dpy, "时间折算系数")?;
    if q_el >= q_r {
        return Err("经济极限产量 q_el 必须小于当前产量 q_r".to_string());
    }
    let dt_abn = (q_r - q_el) / (q_r * d_r);
    let n_rr = dpy * (q_r * q_r - q_el * q_el) / (2.0 * q_r * d_r);
    Ok(LinearForecast { dt_abn, t_abn: t_r + dt_abn, n_r: n_pr + n_rr, n_rr, n_rt: n_pr + dpy * q_r / (2.0 * d_r) })
}

pub struct UnifiedOut {
    pub q_dt: f64,
    pub t_abn: f64,
    pub n_r: f64,
    pub n_rr: f64,
    pub n_rt: f64,
}

/// 统一递减方程（Arps 通式）预测：
///   q(Δt)=q_r[1+nD_rΔt]^(−1/n)；
///   Δt_abn = [(q_r/q_el)^n − 1]/(n·D_r)（n=0 时为 ln(q_r/q_el)/D_r）；
///   可采增量 ΔN_p = DPY·q_r/[(n−1)D_r]·[(q_r/q_el)^(n−1) − 1]，n=0 时 DPY(q_r−q_el)/D_r，
///   n=1（调和递减）时 DPY·(q_r/D_r)·ln(q_r/q_el)；技术可采（q_el→0，n<1）：DPY·q_r/[(1−n)D_r]。
pub fn unified_forecast(
    q_r: f64,
    d_r: f64,
    n: f64,
    q_el: f64,
    n_pr: f64,
    dpy: f64,
    dt: f64,
) -> Result<UnifiedOut, String> {
    positive(q_r, "当前产量 q_r")?;
    positive(d_r, "初始递减率 D_r")?;
    positive(q_el, "经济极限产量 q_el")?;
    nonneg(n_pr, "已产油量 N_pr")?;
    positive(dpy, "时间折算系数")?;
    nonneg(dt, "预测时间 Δt")?;
    if !(-0.2..=1.5).contains(&n) {
        return Err(format!("递减指数 n={:.3} 超出常用范围（−0.2~1.5，指数 0、双曲 0~1、调和 1）", n));
    }
    if q_el >= q_r {
        return Err("经济极限产量 q_el 必须小于当前产量 q_r".to_string());
    }
    if n.abs() < 1e-9 {
        let q_dt = q_r * (-d_r * dt).exp();
        let dt_abn = (q_r / q_el).ln() / d_r;
        let n_rr = dpy * (q_r - q_el) / d_r;
        return Ok(UnifiedOut { q_dt, t_abn: dt_abn, n_r: n_pr + n_rr, n_rr, n_rt: n_pr + dpy * q_r / d_r });
    }
    let u = 1.0 + n * d_r * dt;
    if u <= 0.0 {
        return Err("1 + n·D_r·Δt ≤ 0：超出该递减模型的有效时间".to_string());
    }
    let q_dt = q_r * u.powf(-1.0 / n);
    let dt_abn = ((q_r / q_el).powf(n) - 1.0) / (n * d_r);
    let n_rr = if (n - 1.0).abs() < 1e-9 {
        dpy * (q_r / d_r) * (q_r / q_el).ln()
    } else {
        dpy * q_r / ((n - 1.0) * d_r) * ((q_r / q_el).powf(n - 1.0) - 1.0)
    };
    if n_rr <= 0.0 || !n_rr.is_finite() {
        return Err(format!("可采增量 ΔNp={:.4} 异常（请检查 n、D_r、q_el）", n_rr));
    }
    let n_rt = if n < 1.0 - 1e-9 {
        n_pr + dpy * q_r / ((1.0 - n) * d_r)
    } else {
        n_pr + n_rr
    };
    Ok(UnifiedOut { q_dt, t_abn: dt_abn, n_r: n_pr + n_rr, n_rr, n_rt })
}

/// Lanczos 近似 Γ(x)（x>0），用于翁氏模型可采储量。
pub fn gamma_fn(x: f64) -> f64 {
    const COEF: [f64; 9] = [
        0.99999999999980993, 676.5203681218851, -1259.1392167224028, 771.32342877765313,
        -176.61502916214059, 12.507343278686905, -0.13857109526572012, 9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    if x < 0.5 {
        std::f64::consts::PI / ((std::f64::consts::PI * x).sin() * gamma_fn(1.0 - x))
    } else {
        let z = x - 1.0;
        let mut a = COEF[0];
        let t = z + 7.5;
        for (i, &c) in COEF.iter().enumerate().skip(1) {
            a += c / (z + i as f64);
        }
        (2.0 * std::f64::consts::PI).sqrt() * t.powf(z + 0.5) * (-t).exp() * a
    }
}

/// 翁氏模型：Q = a·t^b·e^(−c·t)；峰值时间 t_max = b/c，
/// 峰值产量 Q_max = a·(b/(c·e))^b，最终可采储量 N_R = a·Γ(b+1)/c^(b+1)。
pub fn weng(a: f64, b: f64, c: f64) -> Result<(f64, f64, f64), String> {
    positive(a, "参数 a")?;
    positive(b, "参数 b")?;
    positive(c, "参数 c")?;
    if b <= -1.0 {
        return Err("b 必须大于 −1，否则可采储量积分发散".to_string());
    }
    let t_max = b / c;
    let q_max = a * (b / (c * std::f64::consts::E)).powf(b);
    let n_r = a * gamma_fn(b + 1.0) / c.powf(b + 1.0);
    Ok((t_max, q_max, n_r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_fit_ex9_1() {
        let t = [4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let q = [15.97, 13.78, 11.89, 10.26, 8.85, 7.64, 6.59];
        let f = exp_fit(&t, &q).unwrap();
        assert!((f.d - 0.147514).abs() < 1e-4, "D={}", f.d);
        assert!((f.q0 - 28.8116).abs() < 0.01, "q0={}", f.q0);
        assert!(f.r2 > 0.9999);
    }

    #[test]
    fn exp_forecast_ex9_1() {
        let f = exp_forecast(6.590544, 0.14751419, 1.0, 10.0, 342.29, 1.0).unwrap();
        assert!((f.dt_abn - 12.7827).abs() < 0.01, "dt={}", f.dt_abn);
        assert!((f.n_r - 380.188).abs() < 0.02, "NR={}", f.n_r);
        assert!((f.n_rr - 37.898).abs() < 0.01, "NRR={}", f.n_rr);
    }

    #[test]
    fn linear_fit_ex9_2() {
        let t = [3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let q = [18.1, 17.01, 15.99, 14.95, 14.05, 12.98, 12.01, 10.97];
        let f = linear_fit(&t, &q).unwrap();
        assert!((f.a - 21.0725).abs() < 0.01, "a={}", f.a);
        assert!((f.b - 1.01).abs() < 0.01, "b={}", f.b);
        let fc = linear_forecast(10.9725, 0.0920483, 1.0, 10.0, 155695.35, 365.0).unwrap();
        assert!((fc.dt_abn - 9.8738).abs() < 0.01, "dt={}", fc.dt_abn);
        assert!((fc.n_r - 177269.3).abs() < 1.0, "NR={}", fc.n_r);
    }

    #[test]
    fn unified_n0_matches_exponential() {
        let e = exp_forecast(6.590544, 0.14751419, 1.0, 10.0, 342.29, 1.0).unwrap();
        let u = unified_forecast(6.590544, 0.14751419, 0.0, 1.0, 342.29, 1.0, 5.0).unwrap();
        assert!((u.n_r - e.n_r).abs() < 1e-6);
        assert!((u.t_abn - e.dt_abn).abs() < 1e-6);
        assert!((u.q_dt - 6.590544 * (-0.14751419_f64 * 5.0).exp()).abs() < 1e-6);
    }
}