//! 第 5 章 气藏物质平衡：气藏拟压力 pp=p/Z、p/Z 指示曲线（最小二乘）、
//! 定容气藏物质平衡预测与采收率、水驱气藏视地质储量 Ga。
//!
//! 约定：天然气体积为地面标准条件体积；标准条件 p_sc=0.101325 MPa、T_sc=293.15 K、Z_sc=1。

use super::{fraction, positive};

pub const P_SC: f64 = 0.101325;
pub const T_SC: f64 = 293.15;

/// 线性最小二乘 y = a + b·x，返回 (a, b, r²)。（附录 A 同样使用此实现）
pub fn linfit(x: &[f64], y: &[f64]) -> Result<(f64, f64, f64), String> {
    if x.len() != y.len() || x.len() < 2 {
        return Err("x 与 y 长度必须一致且不少于 2 点".to_string());
    }
    let n = x.len() as f64;
    let mx = x.iter().sum::<f64>() / n;
    let my = y.iter().sum::<f64>() / n;
    let sxx = x.iter().map(|v| (v - mx).powi(2)).sum::<f64>();
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let syy = y.iter().map(|v| (v - my).powi(2)).sum::<f64>();
    if sxx == 0.0 {
        return Err("x 数据不能全部相同".to_string());
    }
    let b = sxy / sxx;
    let a = my - b * mx;
    let r2 = if syy > 0.0 { (sxy * sxy) / (sxx * syy) } else { 1.0 };
    Ok((a, b, r2))
}

pub struct IndicatorFit {
    pub a: f64,
    pub b: f64, // 下降斜率（正值，MPa/(10⁸m³)）
    pub r2: f64,
    pub g: f64, // 动态地质储量（10⁸ m³）= a / b
}

/// 气藏生产指示曲线 y = a − b·Gp（Gp 单位 10⁸ m³，y 为 pp/pF/pH，单位 MPa）。
/// 式 5.1.18 / 5.2.24 / 5.3.22：横轴截距 G = a / b。
pub fn fit_indicator(gp: &[f64], y: &[f64]) -> Result<IndicatorFit, String> {
    if gp.len() != y.len() || gp.len() < 2 {
        return Err("Gp 与 y 序列长度必须一致且不少于 2 点".to_string());
    }
    let (a, slope, r2) = linfit(gp, y)?;
    let b = -slope;
    if b <= 0.0 {
        return Err("指示曲线斜率非负（压力应随累产气量下降），请检查数据顺序或单位".to_string());
    }
    Ok(IndicatorFit { a, b, r2, g: a / b })
}

/// 定容气藏物质平衡预测（式 5.1.17、5.1.20、5.1.24）：
///   Gp = G·[1 − (p/Z)/(pi/Zi)]；G_res = G·(p/Z)/(pi/Zi)；ER = 1 − (p_abd/Z_abd)/(pi/Zi)。
/// 输入：G(10⁸ m³)、pi(MPa)、Zi、p(MPa)、Z、p_abd(MPa)、Z_abd。
/// 返回：(Gp 10⁸m³, G_res 10⁸m³, 采出程度, ER)。
pub fn gas_volumetric_predict(
    g: f64,
    pi: f64,
    zi: f64,
    p: f64,
    z: f64,
    p_abd: f64,
    z_abd: f64,
) -> Result<(f64, f64, f64, f64), String> {
    positive(g, "地质储量 G")?;
    positive(pi, "原始压力 pi")?;
    positive(zi, "原始偏差因子 Zi")?;
    positive(p, "当前压力 p")?;
    positive(z, "当前偏差因子 Z")?;
    positive(p_abd, "废弃压力 p_abd")?;
    positive(z_abd, "废弃偏差因子 Z_abd")?;
    let r = (p / z) / (pi / zi);
    if r > 1.0 {
        return Err(format!("当前 p/Z={:.3} 高于原始 pi/Zi，采出程度为负，请检查压力或偏差因子", p / z));
    }
    let gp = g * (1.0 - r);
    let gres = g * r;
    let er = 1.0 - (p_abd / z_abd) / (pi / zi);
    if !(0.0..=1.0).contains(&er) {
        return Err(format!("废弃压力 p_abd/Z_abd 高于原始拟压力，采收率 ER={:.3} 不在 0~1 内", er));
    }
    Ok((gp, gres, 1.0 - r, er))
}

/// 天然气体积系数 Bg（式 5.1.14 / 2.1.16）：Bg = (p_sc/T_sc)·(Z·T/p)。
pub fn bg(p: f64, t_k: f64, z: f64) -> Result<f64, String> {
    positive(p, "压力 p")?;
    positive(t_k, "温度 T")?;
    positive(z, "偏差因子 Z")?;
    Ok((P_SC / T_SC) * (z * t_k / p))
}

/// 气藏容积压缩系数（式 5.2.12）：c_c = (c_p + Swc·c_w)/(1 − Swc)。
pub fn gas_volume_compressibility(cp: f64, cw: f64, swc: f64) -> Result<f64, String> {
    super::nonneg(cp, "岩石压缩系数 cp")?;
    super::nonneg(cw, "地层水压缩系数 cw")?;
    fraction(swc, "束缚水饱和度 Swc")?;
    if swc >= 0.999 {
        return Err("Swc 必须小于 1".to_string());
    }
    Ok((cp + swc * cw) / (1.0 - swc))
}

/// 水驱气藏视地质储量（式 5.5.2）：
/// Ga = (Gp·Bg + Wp·Bw) / [Bg − Bgi·(1 − c_c·(pi − p))]。
/// 输入 Gp(10⁸m³)、Wp(10⁴m³)、Bw、p(MPa)、Z、pi(MPa)、Zi、T(K)、cc(MPa⁻¹)。
pub fn apparent_ogip(
    gp_1e8: f64,
    wp_1e4: f64,
    bw: f64,
    p: f64,
    z: f64,
    pi: f64,
    zi: f64,
    t_k: f64,
    cc: f64,
) -> Result<(f64, f64, f64), String> {
    super::nonneg(gp_1e8, "累产气量 Gp")?;
    super::nonneg(wp_1e4, "累产水量 Wp")?;
    positive(bw, "地层水体积系数 Bw")?;
    let bg_v = bg(p, t_k, z)?;
    let bgi = bg(pi, t_k, zi)?;
    let denom = bg_v - bgi * (1.0 - cc * (pi - p));
    if denom <= 0.0 {
        return Err("分母 Bg − Bgi(1 − cc·Δp) ≤ 0，数据不合理".to_string());
    }
    // 统一到 10⁸ m³：Gp 已是 10⁸ m³，Wp·Bw 的 10⁴ m³ 换成 10⁸ m³ 乘 1e-4
    let num = gp_1e8 * bg_v + wp_1e4 * bw * 1.0e-4;
    let ga = num / denom;
    Ok((ga, bg_v, bgi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicator_ex5_9() {
        // 习题5.9 定容气藏模型：Gp(10⁸m³) 与 p/Z(MPa)
        let gp = [0.0, 2.22, 4.65, 6.28, 9.88, 11.68];
        let y = [38.6972477064, 37.9339622642, 37.0980392157, 36.5454545455, 35.3157894737, 34.6956521739];
        let f = fit_indicator(&gp, &y).unwrap();
        assert!((f.a - 38.6945).abs() < 0.01, "a={}", f.a);
        assert!((f.g - 113.045).abs() < 0.02, "G={}", f.g);
        assert!(f.r2 > 0.9999);
    }

    #[test]
    fn predict_ex5_9() {
        // 习题5.9：G=113.04473×10⁸m³，pi=42.18, Zi=1.09 (ppi=38.694528)，p=25, Z=0.792638
        let ppi = 42.18 / 1.09;
        let (gp, gres, rec, er) =
            gas_volumetric_predict(113.04473, 42.18, 1.09, 25.0, 0.792638, 5.0, 0.95).unwrap();
        assert!((gp - 20.901).abs() < 0.02, "Gp={gp}");
        assert!((gres + gp - 113.04473).abs() < 1e-6);
        assert!((rec - (1.0 - (25.0 / 0.792638) / ppi)).abs() < 1e-9);
        assert!((er - 0.863982).abs() < 1e-4, "ER={er}");
    }

    #[test]
    fn apparent_ogip_ex5_10() {
        // 习题5.10：Gp=50×10⁸m³, Wp=20×10⁴m³, Bw=1.05, p=43, Z=1.122, pi=80, Zi=1.496, T=401.15K, cc=2.6667e-4
        let (ga, _, _) = apparent_ogip(50.0, 20.0, 1.05, 43.0, 1.122, 80.0, 1.496, 401.15, 0.00026666667).unwrap();
        assert!((ga - 174.172).abs() < 0.05, "Ga={ga}");
    }
}