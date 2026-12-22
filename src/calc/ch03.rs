//! 第 3 章 油气藏岩石：孔隙度/渗透率统计、非均质分级、岩石压缩系数、
//! 毛管压力与孔喉/液面高度、相渗端点与驱油效率、应力敏感指数。

use super::{fraction, nonneg, positive};

pub fn cv_grade(cv: f64) -> &'static str {
    if cv.abs() < 1e-12 {
        "完全均质"
    } else if cv < 0.3 {
        "弱非均质"
    } else if cv < 0.7 {
        "中等非均质"
    } else if cv <= 1.0 {
        "强非均质"
    } else {
        "超强非均质"
    }
}

pub struct SampleStats {
    pub mean: f64,
    pub sigma: f64,
    pub cv: f64,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub geo: f64,
    pub harm: f64,
    pub grade: &'static str,
}

/// 孔隙度样本（输入为百分数 %）统计：算术/几何/调和平均、总体标准差（除以 n）、变异系数、极差。
/// 式 3.1.14–3.1.20、3.1.26。注意教材用总体标准差（分母 n）。
pub fn porosity_stats(phi_pct: &[f64]) -> Result<SampleStats, String> {
    if phi_pct.is_empty() {
        return Err("孔隙度样本不能为空".to_string());
    }
    for &v in phi_pct {
        if !v.is_finite() || v <= 0.0 || v >= 100.0 {
            return Err(format!("孔隙度样本 {} 必须在 (0, 100) % 内", v));
        }
    }
    let n = phi_pct.len() as f64;
    let mean = phi_pct.iter().sum::<f64>() / n;
    let var = phi_pct.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
    let sigma = var.sqrt();
    let cv = sigma / mean;
    let geo = (phi_pct.iter().map(|x| x.ln()).sum::<f64>() / n).exp();
    let harm = n / phi_pct.iter().map(|x| 1.0 / x).sum::<f64>();
    let min = phi_pct.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = phi_pct.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    Ok(SampleStats { mean, sigma, cv, min, max, range: max - min, geo, harm, grade: cv_grade(cv) })
}

pub struct PermStats {
    pub mean: f64,
    pub sigma: f64,
    pub cv: f64,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub tk: f64,
    pub rmm: f64,
    pub grade: &'static str,
}

/// 渗透率样本统计（式 3.2.15–3.2.23）：变异系数 Vk、突进系数 Tk=kmax/k̄、极比 Rmm=kmax/kmin。
pub fn perm_stats(k_md: &[f64]) -> Result<PermStats, String> {
    if k_md.is_empty() {
        return Err("渗透率样本不能为空".to_string());
    }
    for &v in k_md {
        if !(v.is_finite() && v > 0.0) {
            return Err("渗透率样本必须为正数".to_string());
        }
    }
    let n = k_md.len() as f64;
    let mean = k_md.iter().sum::<f64>() / n;
    let sigma = (k_md.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
    let cv = sigma / mean;
    let min = k_md.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = k_md.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    Ok(PermStats {
        mean,
        sigma,
        cv,
        min,
        max,
        range: max - min,
        tk: max / mean,
        rmm: max / min,
        grade: cv_grade(cv),
    })
}

/// 岩石压缩系数（李传亮 2003，式 3.5.19、3.5.23、3.5.24）：
/// c_s = 3(1−2ν)/E_s，E_s = E/(1−φ)，c_p = φ/(1−φ)·c_s = 3(1−2ν)φ/E。
/// 输入 E(MPa)、ν、φ → (c_s, c_p) MPa⁻¹。
pub fn rock_compressibility(e_mpa: f64, nu: f64, phi: f64) -> Result<(f64, f64), String> {
    positive(e_mpa, "岩石弹性模量 E")?;
    fraction(phi, "孔隙度 φ")?;
    if phi >= 0.999 {
        return Err("孔隙度 φ 应远小于 1".to_string());
    }
    if !(-1.0 < nu && nu < 0.5) {
        return Err("泊松比 ν 必须在 (-1, 0.5) 内".to_string());
    }
    let e_s = e_mpa / (1.0 - phi);
    let c_s = 3.0 * (1.0 - 2.0 * nu) / e_s;
    let c_p = phi / (1.0 - phi) * c_s;
    Ok((c_s, c_p))
}

/// 毛管压力（Laplace 公式）：Pc = 2σcosθ/r；空气-水毛管上升高度 h = Pc/(Δρ·g)。
/// σ N/m，θ °，r μm，Δρ g/cm³ → (Pc MPa, h m)。g=9.81。
pub fn capillary_rise(sigma: f64, theta_deg: f64, r_um: f64, drho: f64) -> Result<(f64, f64), String> {
    positive(sigma, "界面张力 σ")?;
    positive(r_um, "孔喉半径 r")?;
    positive(drho, "密度差 Δρ")?;
    let r = r_um * 1.0e-6;
    let pc_pa = 2.0 * sigma * (theta_deg.to_radians()).cos() / r;
    let pc_mpa = pc_pa / 1.0e6;
    let drho_si = drho * 1000.0;
    let h = pc_pa / (drho_si * 9.81);
    Ok((pc_mpa, h))
}

/// 驱油效率与两相共流区宽度（相渗端点）：Ed = (1 − Swc − Sor)/(1 − Swc)，ΔSw = 1 − Swc − Sor。
pub fn relperm_endpoints(swc: f64, sor: f64) -> Result<(f64, f64), String> {
    fraction(swc, "束缚水饱和度 Swc")?;
    fraction(sor, "残余油饱和度 Sor")?;
    if swc + sor >= 1.0 {
        return Err("Swc + Sor 必须小于 1（两相共流区宽度需为正）".to_string());
    }
    let width = 1.0 - swc - sor;
    let ed = width / (1.0 - swc);
    Ok((ed, width))
}

/// 应力敏感指数（式 3.6.8–3.6.9）：SI_p = 1 − exp(−b·φ·Δp)，评价统一取 Δp=10 MPa。
pub fn stress_sensitivity(b: f64, phi: f64, dp: f64) -> Result<(f64, &'static str), String> {
    nonneg(b, "应力敏感系数 b")?;
    fraction(phi, "孔隙度 φ")?;
    nonneg(dp, "压降 Δp")?;
    let si = 1.0 - (-b * phi * dp).exp();
    let grade = if si < 0.0 {
        "负敏感"
    } else if si <= 0.1 {
        "弱敏感"
    } else if si <= 0.3 {
        "中等敏感"
    } else if si <= 0.5 {
        "强敏感"
    } else {
        "超强敏感"
    };
    Ok((si, grade))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porosity_ex3_5a() {
        let s = porosity_stats(&[8.0, 10.0, 10.0, 14.0, 14.0, 14.0, 16.0, 16.0, 18.0]).unwrap();
        assert!((s.mean - 13.3333).abs() < 1e-3, "{}", s.mean);
        assert!((s.sigma - 3.12694).abs() < 1e-4, "{}", s.sigma);
        assert!((s.cv - 0.234521).abs() < 1e-5, "{}", s.cv);
        assert_eq!(s.grade, "弱非均质");
        assert!((s.range - 10.0).abs() < 1e-9);
    }

    #[test]
    fn perm_ex3_5b() {
        let s = perm_stats(&[6.0, 10.0, 10.0, 20.0, 20.0, 20.0, 30.0, 30.0, 40.0]).unwrap();
        assert!((s.mean - 20.6667).abs() < 1e-3);
        assert!((s.cv - 0.508001).abs() < 2e-5);
        assert_eq!(s.grade, "中等非均质");
        assert!((s.tk - 1.93548).abs() < 1e-4);
        assert!((s.rmm - 6.66667).abs() < 1e-4);
    }

    #[test]
    fn compressibility_ex3_51() {
        let (cs, cp) = rock_compressibility(50000.0, 0.3, 0.1).unwrap();
        assert!((cs - 2.16e-5).abs() < 1e-9, "cs={cs}");
        assert!((cp - 2.4e-6).abs() < 1e-10, "cp={cp}");
    }

    #[test]
    fn capillary_ex3_33() {
        let (pc, h) = capillary_rise(0.072, 10.0, 5.0, 1.0).unwrap();
        assert!((pc - 0.0283625).abs() < 1e-6, "pc={pc}");
        assert!((h - 2.89118).abs() < 2e-3, "h={h}");
    }

    #[test]
    fn relperm_ex3_35() {
        let (ed, w) = relperm_endpoints(0.3, 0.25).unwrap();
        assert!((ed - 0.642857).abs() < 1e-5);
        assert!((w - 0.45).abs() < 1e-9);
    }

    #[test]
    fn stress_ex3_65() {
        let (si, grade) = stress_sensitivity(0.0493032, 0.1, 10.0).unwrap();
        assert!((si - 0.0481075).abs() < 1e-5, "si={si}");
        assert_eq!(grade, "弱敏感");
    }
}