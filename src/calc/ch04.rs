//! 第 4 章 油气藏压力与温度：压力系数/压力状态、压深方程与地应力、
//! 温深方程与地温梯度（教材取 g=9.8 m/s²、p_air=0.101325 MPa）。

use super::{fraction, positive};

pub const P_AIR: f64 = 0.101325;
pub const G: f64 = 9.8;

pub fn pressure_coef_class(alpha: f64) -> &'static str {
    if alpha < 0.8 {
        "异常低压"
    } else if alpha <= 1.2 {
        "正常压力"
    } else {
        "异常高压"
    }
}

pub fn gradient_class(gt: f64) -> &'static str {
    if gt < 25.0 {
        "异常低温"
    } else if gt <= 35.0 {
        "正常地温"
    } else {
        "异常高温"
    }
}

/// 压力系数（习题4.3）：p_w = p_air + ρ_w·g·D；α = p_f/p_w；β = α − 1。
/// 输入 p_f(MPa)、D(m)、ρ_w(g/cm³) → (p_w, α, β, 分级)。
pub fn pressure_state(p_f: f64, depth_m: f64, rho_w: f64) -> Result<(f64, f64, f64, &'static str), String> {
    positive(p_f, "实测地层压力 p_f")?;
    positive(depth_m, "深度 D")?;
    positive(rho_w, "地层水密度 ρw")?;
    let d_km = depth_m / 1000.0;
    let p_w = P_AIR + rho_w * G * d_km;
    let alpha = p_f / p_w;
    let beta = alpha - 1.0;
    Ok((p_w, alpha, beta, pressure_coef_class(alpha)))
}

/// 温深方程（式 4.2.1）：T = T0 + G_T·(D/1000)；返回 (T ℃, 梯度分级)。
/// 输入 T0(℃)、G_T(℃/km)、D(m)。
pub fn geothermal(t0: f64, gt: f64, depth_m: f64) -> Result<(f64, &'static str), String> {
    if !t0.is_finite() {
        return Err("地表温度 T0 无效".to_string());
    }
    positive(gt, "地温梯度 G_T")?;
    positive(depth_m, "深度 D")?;
    let t = t0 + gt * depth_m / 1000.0;
    Ok((t, gradient_class(gt)))
}

/// 正常压力地层的上覆压力、骨架应力与流体压力（习题4.1，式 4.1.x）：
/// ρ_r = (1−φ)ρ_s + φρ_w；p_w = p_air + ρ_w g D；p_s = p_air + ρ_s g D；
/// p_ob = (1−φ)p_s + φ p_w = p_air + ρ_r g D。D 用 km，压力 MPa。
pub fn overburden_stresses(
    depth_m: f64,
    phi: f64,
    rho_w: f64,
    rho_s: f64,
) -> Result<(f64, f64, f64, f64), String> {
    positive(depth_m, "深度 D")?;
    fraction(phi, "孔隙度 φ")?;
    positive(rho_w, "地层水密度 ρw")?;
    positive(rho_s, "骨架密度 ρs")?;
    let d_km = depth_m / 1000.0;
    let rho_r = (1.0 - phi) * rho_s + phi * rho_w;
    let p_w = P_AIR + rho_w * G * d_km;
    let p_s = P_AIR + rho_s * G * d_km;
    let p_ob = (1.0 - phi) * p_s + phi * p_w;
    Ok((rho_r, p_w, p_s, p_ob))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressure_ex4_3() {
        let (pw, alpha, beta, class) = pressure_state(40.0, 3000.0, 1.0).unwrap();
        assert!((pw - 29.5013).abs() < 1e-4);
        assert!((alpha - 1.3559).abs() < 1e-4, "α={alpha}");
        assert!((beta - 0.3559).abs() < 1e-4);
        assert_eq!(class, "异常高压");
    }

    #[test]
    fn temp_ex4_10() {
        let (t, class) = geothermal(26.8247, 19.2318, 2800.0).unwrap();
        assert!((t - 80.6736).abs() < 0.02, "T={t}");
        assert_eq!(class, "异常低温");
    }

    #[test]
    fn stress_ex4_1() {
        let (rho_r, pw, ps, pob) = overburden_stresses(3000.0, 0.20, 1.0, 2.65).unwrap();
        assert!((rho_r - 2.32).abs() < 1e-9);
        assert!((pw - 29.5013).abs() < 1e-4);
        assert!((ps - 78.0113).abs() < 1e-4);
        assert!((pob - 68.3093).abs() < 1e-4);
    }
}