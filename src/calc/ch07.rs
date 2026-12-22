//! 第 7 章 油井试井：表皮与完善程度、稳定试井指示曲线、Horner 压力恢复、导压系数与探测半径。
//!
//! 单位沿用教材例题：q m³/d、k mD（10⁻³μm²）、μ mPa·s、h m、p MPa、t s/ks（按工具说明）。

use super::ch05::linfit;
use super::{nonneg, positive};

pub struct Damage {
    pub pe: f64,
    pub dp: f64,
    pub dp_f: f64,
    pub dp_s: f64,
    pub fe: f64,
    pub df: f64,
    pub r_we: f64,
    pub j: f64,
    pub level: &'static str,
}

/// 表皮因子、附加压降、流动效率与完善程度（习题7.7）：
/// ln rD = ln(re/rw)；Δp_f = qμ/(2πkh)·ln(re/rw)；Δp_s = qμ/(2πkh)·s；
/// FE = Δp_f/(Δp_f+Δp_s) = ln(re/rw)/[ln(re/rw)+s]；r_we = rw·e^(−s)。
pub fn well_damage(q: f64, pwf: f64, k: f64, h: f64, mu: f64, re: f64, rw: f64, s: f64) -> Result<Damage, String> {
    nonneg(q, "产量 q")?;
    positive(k, "渗透率 k")?;
    positive(h, "油层厚度 h")?;
    positive(mu, "原油黏度 μ")?;
    positive(re, "供给半径 re")?;
    positive(rw, "井筒半径 rw")?;
    if re <= rw {
        return Err("供给半径 re 必须大于井筒半径 rw".to_string());
    }
    let ln_r = (re / rw).ln();
    let coeff = q * mu / (2.0 * std::f64::consts::PI * k * h);
    let dp_f = coeff * ln_r;
    let dp_s = coeff * s;
    let dp = dp_f + dp_s;
    if dp <= 0.0 {
        return Err("总压降 Δp ≤ 0（s 过负），请检查表皮因子".to_string());
    }
    let fe = dp_f / dp;
    let df = dp_s / dp;
    let r_we = rw * (-s).exp();
    let level = if s > 10.0 {
        "严重伤害"
    } else if s >= 5.0 {
        "中等伤害"
    } else if s > 0.0 {
        "轻度伤害"
    } else if s == 0.0 {
        "完善井"
    } else {
        "超完善井（地层改善）"
    };
    Ok(Damage { pe: pwf + dp, dp, dp_f, dp_s, fe, df, r_we, j: q / dp, level })
}

pub struct IprFit {
    pub pe: f64,
    pub j: f64,
    pub b: f64,
    pub q_aof: f64,
    pub r2: f64,
}

/// 稳定试井指示曲线（习题7.10）：pwf = pe − (1/J)·q。拟合 pwf 对 q 的直线，
/// 截距 pe、斜率 −b（b=1/J），无阻流量 q_AOF = J·pe = pe/b。
pub fn ipr_fit(q_list: &[f64], pwf_list: &[f64]) -> Result<IprFit, String> {
    if q_list.len() != pwf_list.len() || q_list.len() < 2 {
        return Err("产量与流压序列长度必须一致且不少于 2 点".to_string());
    }
    for &q in q_list {
        positive(q, "产量 q")?;
    }
    let (a, slope, r2) = linfit(q_list, pwf_list)?;
    let b = -slope;
    if b <= 0.0 {
        return Err("指示曲线斜率非负（流压应随产量增大而下降），请检查数据".to_string());
    }
    let j = 1.0 / b;
    Ok(IprFit { pe: a, j, b, q_aof: j * a, r2 })
}

pub struct HornerFit {
    pub m: f64,
    pub p_star: f64,
    pub r2: f64,
    pub kh_over_mu: f64,
    pub kh: f64,
    pub k: f64,
    pub eta: f64,
}

/// Horner 压力恢复解释（习题7.17）：Horner 时间 t_H=(tp+Δt)/Δt；
/// 对 p_ws ~ ln(t_H) 线性回归得斜率 −m（m>0），p* = 截距；
/// kh/μ = q/(4πm)，η = k/(μ·φ·c_t)。
pub fn horner_buildup(
    q: f64,
    mu: f64,
    h: f64,
    phi: f64,
    ct: f64,
    tp: f64,
    dt: &[f64],
    pws: &[f64],
) -> Result<HornerFit, String> {
    positive(q, "产量 q")?;
    positive(mu, "黏度 μ")?;
    positive(h, "厚度 h")?;
    positive(phi, "孔隙度 φ")?;
    positive(ct, "总压缩系数 ct")?;
    positive(tp, "生产时间 tp")?;
    if dt.len() != pws.len() || dt.len() < 2 {
        return Err("Δt 与 p_ws 序列长度必须一致且不少于 2 点".to_string());
    }
    let mut xs = Vec::with_capacity(dt.len());
    for &d in dt {
        positive(d, "关井时间 Δt")?;
        xs.push(((tp + d) / d).ln());
    }
    let (a, slope, r2) = linfit(&xs, pws)?;
    if slope >= 0.0 {
        return Err("Horner 曲线应随 ln(t_H) 增大而下降（斜率应为负）".to_string());
    }
    let m = -slope;
    let kh_over_mu = q / (4.0 * std::f64::consts::PI * m);
    let kh = kh_over_mu * mu;
    let k = kh / h;
    let eta = k / (mu * phi * ct);
    Ok(HornerFit { m, p_star: a, r2, kh_over_mu, kh, k, eta })
}

/// 导压系数与探测半径（习题7.14、7.20）：η = k/(μ·φ·c_t)；r_inv = 2√(η·t)。
/// 单位约定与教材例题一致：η 由输入单位直接相除，t 用 ks（1 d = 86.4 ks）。
pub fn diffusivity_radius(k: f64, mu: f64, phi: f64, ct: f64, t_ks: f64) -> Result<(f64, f64), String> {
    positive(k, "渗透率 k")?;
    positive(mu, "黏度 μ")?;
    positive(phi, "孔隙度 φ")?;
    positive(ct, "总压缩系数 ct")?;
    positive(t_ks, "时间 t")?;
    let eta = k / (mu * phi * ct);
    let r_inv = 2.0 * (eta * t_ks).sqrt();
    Ok((eta, r_inv))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_ex7_7() {
        let d = well_damage(1.0, 20.0, 0.1, 20.0, 1.0, 600.0, 0.1, 3.0).unwrap();
        assert!((d.pe - 20.931018).abs() < 1e-4, "pe={}", d.pe);
        assert!((d.dp_f - 0.692285).abs() < 1e-4);
        assert!((d.dp_s - 0.238732).abs() < 1e-4);
        assert!((d.fe - 0.743579).abs() < 1e-4);
        assert!((d.r_we - 0.004979).abs() < 1e-5);
        assert_eq!(d.level, "轻度伤害");
    }

    #[test]
    fn ipr_ex7_10() {
        let f = ipr_fit(&[50.0, 70.0, 90.0, 110.0], &[40.0, 39.0, 38.0, 37.0]).unwrap();
        assert!((f.pe - 42.5).abs() < 1e-9);
        assert!((f.j - 20.0).abs() < 1e-9);
        assert!((f.q_aof - 850.0).abs() < 1e-6);
    }

    #[test]
    fn horner_ex7_17() {
        let dt = [7.2, 9.0, 10.8, 14.4, 21.6, 28.8, 36.0, 43.2];
        let pws = [33.45, 33.47, 33.49, 33.51, 33.54, 33.56, 33.57, 33.58];
        let q = 0.32679738562091504;
        let f = horner_buildup(q, 1.0, 6.0, 0.15, 0.001325, 388.8, &dt, &pws).unwrap();
        assert!((f.m - 0.075919).abs() < 1e-4, "m={}", f.m);
        assert!((f.p_star - 33.759717).abs() < 1e-3, "p*={}", f.p_star);
        assert!((f.kh_over_mu - 0.342543).abs() < 1e-4, "kh/mu={}", f.kh_over_mu);
        assert!((f.k - 0.057091).abs() < 1e-4, "k={}", f.k);
        assert!((f.eta - 287.248042).abs() < 0.05, "eta={}", f.eta);
    }

    #[test]
    fn radius_ex7_20() {
        let (eta, r) = diffusivity_radius(0.01, 1.0, 0.15, 0.001325, 86.4).unwrap();
        assert!((eta - 50.314465).abs() < 1e-3, "eta={eta}");
        assert!((r - 131.866141).abs() < 0.01, "r={r}");
    }
}