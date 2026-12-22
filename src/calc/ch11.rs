//! 第 11 章 底水油藏：Dupuit 临界产量、不渗透隔板临界产量与增产倍数、带隔板底水油井见水时间（简化式）。
//!
//! 单位：k μm²、h/r/m、ρ t/m³（或 g/cm³）、μ mPa·s、q m³/d、时间 d。重力加速度 g=9.81。
//! 换算式：1 m³/Ms = 0.0864 m³/d（教材例题所用单位制下的换算系数）。

const M3_PER_MS_TO_M3_PER_D: f64 = 0.0864;
const G0: f64 = 9.81;

pub struct Dupuit {
    pub q_c: f64,
    pub delta_rho: f64,
    pub b: f64,
}

/// Dupuit 临界产量（底水油藏，无隔板）：
/// q_c = 0.0864·π·k·(ρ_w − ρ_o)·g·(h_o² − h_p²) / [μ_o·(ln(re/rw) + s)]。
pub fn dupuit_critical_rate(
    k: f64,
    h_o: f64,
    h_p: f64,
    rho_w: f64,
    rho_o: f64,
    mu_o: f64,
    r_e: f64,
    r_w: f64,
    s: f64,
) -> Result<Dupuit, String> {
    if !(h_o > h_p && h_p > 0.0) {
        return Err("要求 h_o > h_p > 0（油层厚度大于射孔/打开厚度）".to_string());
    }
    if !(rho_w > rho_o) {
        return Err("要求水密度 ρ_w > 油密度 ρ_o".to_string());
    }
    if !(r_e > r_w && r_w > 0.0 && k > 0.0 && mu_o > 0.0) {
        return Err("k、μ_o、r_e、r_w 必须为正且 r_e > r_w".to_string());
    }
    let denom = (r_e / r_w).ln() + s;
    if denom <= 0.0 {
        return Err("ln(re/rw) + s 必须为正".to_string());
    }
    let delta_rho = rho_w - rho_o;
    let q_c = std::f64::consts::PI * k * delta_rho * G0 * (h_o * h_o - h_p * h_p) / (mu_o * denom) * M3_PER_MS_TO_M3_PER_D;
    Ok(Dupuit { q_c, delta_rho, b: h_p / h_o })
}

pub struct Baffle {
    pub q_cb: f64,
    pub ratio: f64,
    pub b: f64,
}

/// 不渗透隔板临界产量：
/// q_cb = 0.0864·π·k·(ρ_w − ρ_o)·g·(2·h_o·h_b − h_b²) / [μ_o·ln(re/r_b)]；
/// 隔板增产倍数 = [ln(re/r_w) + s] / ln(re/r_b)。
pub fn baffle_critical_rate(
    k: f64,
    h_o: f64,
    h_b: f64,
    rho_w: f64,
    rho_o: f64,
    mu_o: f64,
    r_e: f64,
    r_b: f64,
    r_w: f64,
    s: f64,
) -> Result<Baffle, String> {
    if !(h_o > h_b && h_b > 0.0) {
        return Err("要求 h_o > h_b > 0（隔板距油水界面高度小于油层厚度）".to_string());
    }
    if !(r_e > r_b && r_b > 0.0 && r_e > r_w && r_w > 0.0) {
        return Err("要求 r_e > r_b > 0 且 r_e > r_w > 0".to_string());
    }
    if !(rho_w > rho_o) {
        return Err("要求水密度 ρ_w > 油密度 ρ_o".to_string());
    }
    if !(k > 0.0 && mu_o > 0.0) {
        return Err("k、μ_o 必须为正".to_string());
    }
    if (r_e / r_w).ln() + s <= 0.0 {
        return Err("ln(re/rw) + s 必须为正".to_string());
    }
    let q_cb = std::f64::consts::PI * k * (rho_w - rho_o) * G0 * (2.0 * h_o * h_b - h_b * h_b) / (mu_o * (r_e / r_b).ln()) * M3_PER_MS_TO_M3_PER_D;
    let ratio = ((r_e / r_w).ln() + s) / (r_e / r_b).ln();
    Ok(Baffle { q_cb, ratio, b: h_b / h_o })
}

/// 带不渗透隔板底水油井见水时间（简化式 11.4.x）：
/// t_bt = 2π·h_o·μ_R·φ/(α·q_o) · [ h_b²/ln(re/r_b) + (1 − b)·α·r_b²/μ_R ]，
/// 其中 μ_R = μ_w/μ_o，b = h_p/h_o，q_o 为地下体积产量 m³/d，时间单位 d。
pub fn breakthrough_baffle(
    h_o: f64,
    h_p: f64,
    h_b: f64,
    phi: f64,
    mu_w: f64,
    mu_o: f64,
    alpha: f64,
    q_o: f64,
    r_e: f64,
    r_b: f64,
) -> Result<f64, String> {
    if !(h_o > h_p && h_p > 0.0 && h_o > h_b && h_b > 0.0 && r_e > r_b && r_b > 0.0) {
        return Err("参数需满足 h_o>h_p>0、h_o>h_b>0、r_e>r_b>0".to_string());
    }
    if q_o <= 0.0 || alpha <= 0.0 || mu_o <= 0.0 || mu_w <= 0.0 || !(0.0 < phi && phi < 1.0) {
        return Err("q_o、α、μ_w、μ_o 必须为正，φ 取 (0,1) 小数".to_string());
    }
    let mu_r = mu_w / mu_o;
    let b = h_p / h_o;
    let bracket = h_b * h_b / (r_e / r_b).ln() + (1.0 - b) * alpha * r_b * r_b / mu_r;
    Ok(2.0 * std::f64::consts::PI * h_o * mu_r * phi / (alpha * q_o) * bracket)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dupuit_sc1() {
        let d = dupuit_critical_rate(0.2, 17.0, 12.0, 1.01, 0.6591, 0.3, 500.0, 0.1, 3.0).unwrap();
        assert!((d.q_c - 7.843).abs() < 0.01, "q_c={}", d.q_c);
    }

    #[test]
    fn baffle_ex11_1() {
        let b = baffle_critical_rate(0.2, 25.0, 10.0, 1.0, 0.7, 1.0, 500.0, 250.0, 0.1, 2.0).unwrap();
        assert!((b.q_cb - 92.197).abs() < 0.05, "q_cb={}", b.q_cb);
        let d = dupuit_critical_rate(0.2, 25.0, 15.0, 1.0, 0.7, 1.0, 500.0, 0.1, 2.0).unwrap();
        assert!((d.q_c - 6.076).abs() < 0.01, "q_c={}", d.q_c);
        assert!((b.ratio - 15.173).abs() < 0.05, "ratio={}", b.ratio);
    }

    #[test]
    fn breakthrough_ex11_1() {
        let t = breakthrough_baffle(25.0, 15.0, 10.0, 0.25, 0.5, 1.0, 0.5, 240.0, 500.0, 250.0).unwrap();
        assert!((t - 4114.22).abs() < 2.0, "t_bt={}", t);
    }
}