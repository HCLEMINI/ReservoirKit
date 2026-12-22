//! 第 1 章 油气藏概述：容积法储量、储量丰度/单储系数、流度与产能指数。

use super::{fraction, nonneg, positive};

/// 油藏容积法地质储量与储量丰度/单储系数（式 1.4.2、1.4.6、1.4.10、1.4.11）。
/// 输入：A(km²)、h(m)、φ(小数)、Swc(小数)、ρos(g/cm³)、Boi。
/// 返回：(N_t 万吨, N_m³ 万 m³, 丰度 10⁴t/km², 单储系数 10⁴t/(km²·m))
pub fn oil_reserves(a_km2: f64, h: f64, phi: f64, swc: f64, rho_os: f64, boi: f64) -> Result<(f64, f64, f64, f64), String> {
    positive(a_km2, "含油面积 A")?;
    positive(h, "有效厚度 h")?;
    fraction(phi, "孔隙度 φ")?;
    fraction(swc, "束缚水饱和度 Swc")?;
    positive(rho_os, "地面原油密度 ρos")?;
    positive(boi, "原油体积系数 Boi")?;

    let a_m2 = a_km2 * 1.0e6;
    let v_o = a_m2 * h * phi * (1.0 - swc);
    let n_m3 = v_o / boi; // 地面 m³
    let n_t = n_m3 * rho_os; // t
    let n_1e4t = n_t / 1.0e4;
    let n_1e4m3 = n_m3 / 1.0e4;
    let abundance = n_t / a_km2 / 1.0e4; // 10⁴ t/km²
    let unit = n_t / (a_km2 * h) / 1.0e4; // 10⁴ t/(km²·m)
    Ok((n_1e4t, n_1e4m3, abundance, unit))
}

/// 气藏容积法地质储量（式 1.4.13 ~ 1.4.17）。
/// 输入：A(km²)、h(m)、φ、Swc、pi(MPa)、Ti(K)、Zi；标准条件 p_sc=0.101325MPa、T_sc=293.15K、Z_sc=1。
/// 返回：(G 亿 m³, Bgi, 丰度 亿 m³/km², 单储系数 10⁴m³/(km²·m))
pub fn gas_reserves(a_km2: f64, h: f64, phi: f64, swc: f64, pi: f64, ti: f64, zi: f64) -> Result<(f64, f64, f64, f64), String> {
    positive(a_km2, "含气面积 A")?;
    positive(h, "有效厚度 h")?;
    fraction(phi, "孔隙度 φ")?;
    fraction(swc, "束缚水饱和度 Swc")?;
    positive(pi, "原始地层压力 pi")?;
    positive(ti, "原始地层温度 Ti")?;
    positive(zi, "偏差因子 Zi")?;

    let p_sc = 0.101325_f64;
    let t_sc = 293.15_f64;
    let v_gi = a_km2 * 1.0e6 * h * phi * (1.0 - swc);
    let bgi = (p_sc / t_sc) * (ti * zi / pi);
    let g = v_gi / bgi;
    let g_1e8 = g / 1.0e8;
    let abundance = g_1e8 / a_km2;
    let unit = g / (a_km2 * h) / 1.0e4;
    Ok((g_1e8, bgi, abundance, unit))
}

/// 流度 λ=k/μ 与采油（产能）指数 J=q/Δp、单位厚度产能指数 Jh。
pub fn mobility_pi(k_md: f64, mu: f64, q: f64, dp: f64, h: f64) -> Result<(f64, f64, f64), String> {
    nonneg(k_md, "有效渗透率 k")?;
    positive(mu, "流体黏度 μ")?;
    nonneg(q, "日产油量 q")?;
    positive(dp, "生产压差 Δp")?;
    positive(h, "油层厚度 h")?;
    let lambda = k_md / mu;
    let j = q / dp;
    let jh = j / h;
    Ok((lambda, j, jh))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oil_reserves_ex1_31() {
        // 习题1.31：A=20km², h=25m, φ=0.15, Swc=0.25, ρos=0.85, Boi=1.2
        let (n_t, n_m3, omega, unit) = oil_reserves(20.0, 25.0, 0.15, 0.25, 0.85, 1.2).unwrap();
        assert!((n_t - 3984.375).abs() < 1e-3, "N(10⁴t)={n_t}");
        assert!((n_m3 - 4687.5).abs() < 1e-3);
        assert!((omega - 199.21875).abs() < 1e-3, "Ω={omega}");
        assert!((unit - 7.96875).abs() < 1e-4, "ω={unit}");
    }

    #[test]
    fn gas_reserves_ex1_32() {
        // 习题1.32：A=20km², h=25m, φ=0.15, Swc=0.25, pi=30MPa, Ti=353.15K, Zi=0.92
        let (g, bgi, omega, unit) = gas_reserves(20.0, 25.0, 0.15, 0.25, 30.0, 353.15, 0.92).unwrap();
        assert!((bgi - 0.00374328).abs() < 1e-7, "Bgi={bgi}");
        assert!((g - 150.2692).abs() < 0.01, "G={g}");
        assert!((omega - 7.51346).abs() < 0.001, "Ω={omega}");
        assert!((unit - 3005.38).abs() < 0.5, "ω={unit}");
    }
}