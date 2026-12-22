//! 第 6 章 油藏物质平衡：弹性驱动指示曲线、弹性采收率、水压驱动物质平衡与驱动指数、
//! 综合驱动物质平衡通式（6.3.28）、Fetkovich 离散水侵。
//!
//! 单位沿用教材例题：N、Np 等为地面体积 m³，压力 MPa，压缩系数 MPa⁻¹，系数无量纲。

use super::{nonneg, positive};

/// 油藏容积压缩系数：c_c = (S_wc·c_w + c_p)/(1 − S_wc)。
pub fn volume_compressibility(cw: f64, cp: f64, swc: f64) -> Result<f64, String> {
    nonneg(cw, "水压缩系数 c_w")?;
    nonneg(cp, "岩石压缩系数 c_p")?;
    if !(0.0..1.0).contains(&swc) {
        return Err("束缚水饱和度 S_wc 须在 [0,1) 内".to_string());
    }
    Ok((swc * cw + cp) / (1.0 - swc))
}

/// 综合压缩系数（有效压缩系数）：c_eff = [(1 − S_wc)·c_o + S_wc·c_w + c_p]/(1 − S_wc)。
pub fn effective_compressibility(co: f64, cw: f64, cp: f64, swc: f64) -> Result<f64, String> {
    nonneg(co, "油压缩系数 c_o")?;
    nonneg(cw, "水压缩系数 c_w")?;
    nonneg(cp, "岩石压缩系数 c_p")?;
    if !(0.0..1.0).contains(&swc) {
        return Err("束缚水饱和度 S_wc 须在 [0,1) 内".to_string());
    }
    let s_oi = 1.0 - swc;
    Ok((s_oi * co + swc * cw + cp) / s_oi)
}

pub struct Indicator {
    pub c_eff: f64,
    pub c_c: f64,
    pub slope: f64,
    pub n_used: usize,
    pub n_reserve: f64,
}

/// 弹性驱动物质平衡指示曲线：Np·Bo = N·Boi·c_eff·Δp，Δp = pi − p。
/// 对 Np·Bo 与 Δp 做无截距最小二乘拟合，斜率 = N·Boi·c_eff → N = 斜率/(Boi·c_eff)。
/// n_pts > 0 时只用前 n_pts 个点（水压驱动油藏取初期弹性直线段）。
pub fn indicator_reserve(
    npbo: &[f64],
    p: &[f64],
    pi: f64,
    boi: f64,
    co: f64,
    cw: f64,
    cp: f64,
    swc: f64,
    n_pts: usize,
) -> Result<Indicator, String> {
    positive(pi, "原始地层压力 pi")?;
    positive(boi, "原始体积系数 Boi")?;
    if npbo.len() != p.len() || npbo.len() < 2 {
        return Err("Np·Bo 与压力序列长度必须一致且不少于 2 点".to_string());
    }
    let n = if n_pts == 0 || n_pts > p.len() { p.len() } else { n_pts };
    if n < 2 {
        return Err("参与拟合的点数至少为 2".to_string());
    }
    let c_eff = effective_compressibility(co, cw, cp, swc)?;
    let c_c = volume_compressibility(cw, cp, swc)?;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    for i in 0..n {
        let dp = pi - p[i];
        if dp <= 0.0 {
            return Err(format!("第 {} 点 Δp = pi − p ≤ 0，请检查压力数据", i + 1));
        }
        nonneg(npbo[i], "Np·Bo")?;
        sxy += dp * npbo[i];
        sxx += dp * dp;
    }
    if sxx <= 0.0 {
        return Err("压力降序列无变化，无法拟合".to_string());
    }
    let slope = sxy / sxx;
    let big_n = slope / (boi * c_eff);
    Ok(Indicator { c_eff, c_c, slope, n_used: n, n_reserve: big_n })
}

/// 弹性采收率（压降至泡点压力 pb）：E_R = Boi·c_eff·(pi − pb)/Bob。
pub fn elastic_recovery(boi: f64, ceff: f64, pi: f64, pb: f64, bob: f64) -> Result<(f64, f64), String> {
    positive(boi, "Boi")?;
    positive(ceff, "c_eff")?;
    positive(bob, "Bob")?;
    positive(pi, "原始压力 pi")?;
    positive(pb, "泡点压力 pb")?;
    if pi <= pb {
        return Err("原始地层压力 pi 必须大于泡点压力 pb（未饱和油藏）".to_string());
    }
    let gap = pi - pb;
    Ok((gap, boi * ceff * gap / bob))
}

pub struct WaterDrive {
    pub c_c: f64,
    pub c_eff: f64,
    pub dp: f64,
    pub w_store: f64,
    pub we: f64,
    pub voidage: f64,
    pub voidage_ratio: f64,
    pub omega: f64,
    pub omega_e: f64,
    pub di_o: f64,
    pub di_c: f64,
    pub di_e: f64,
    pub di_inj: f64,
    pub r_cip: f64,
    pub p_maintain: f64,
    pub p_drop: f64,
    pub energy_index: f64,
}

/// 水压驱动物质平衡：
///   存水量 W = Np·Bo − N·Boi·c_eff·(pi − p)；
///   天然水侵量 We = W − Winj·Bw + Wp·Bw；
///   地下亏空体积 = Np·Bo + Wp·Bw − Winj·Bw；
///   驱动指数：油膨胀 DI_o = N·Boi·c_o·Δp/E_t，岩石-水膨胀 DI_c = N·Boi·c_c·Δp/E_t，
///             水侵 DI_e = We/E_t，注入 DI_inj = Winj·Bw/E_t，E_t = Np·Bo + Wp·Bw；
///   累计注采比 R_cip = Winj·Bw/(Np·Bo + Wp·Bw)；压力保持水平 p/pi；能量指数 pwf/pwfs。
#[allow(clippy::too_many_arguments)]
pub fn water_drive_state(
    big_n: f64,
    boi: f64,
    co: f64,
    cw: f64,
    cp: f64,
    swc: f64,
    pi: f64,
    p: f64,
    npbo: f64,
    wpbw: f64,
    winjbw: f64,
    pwf: f64,
    pwfs: f64,
) -> Result<WaterDrive, String> {
    positive(big_n, "地质储量 N")?;
    positive(boi, "Boi")?;
    positive(pi, "原始压力 pi")?;
    nonneg(npbo, "Np·Bo")?;
    nonneg(wpbw, "Wp·Bw")?;
    nonneg(winjbw, "Winj·Bw")?;
    let c_c = volume_compressibility(cw, cp, swc)?;
    let c_eff = effective_compressibility(co, cw, cp, swc)?;
    let dp = pi - p;
    if dp < 0.0 {
        return Err("当前压力 p 高于原始压力 pi，请检查数据".to_string());
    }
    let n_boi = big_n * boi;
    let w_store = npbo - n_boi * c_eff * dp;
    let we = w_store - winjbw + wpbw;
    let voidage = npbo + wpbw - winjbw;
    let et = npbo + wpbw;
    if et <= 0.0 {
        return Err("Np·Bo + Wp·Bw 必须为正（驱动指数无定义）".to_string());
    }
    let eo = n_boi * co * dp;
    let ec = n_boi * c_c * dp;
    let einj = winjbw;
    let energy_index = if pwfs > 0.0 && pwf > 0.0 { pwf / pwfs } else { f64::NAN };
    Ok(WaterDrive {
        c_c,
        c_eff,
        dp,
        w_store,
        we,
        voidage,
        voidage_ratio: voidage / n_boi,
        omega: w_store / n_boi,
        omega_e: we / n_boi,
        di_o: eo / et,
        di_c: ec / et,
        di_e: we / et,
        di_inj: einj / et,
        r_cip: winjbw / et,
        p_maintain: p / pi,
        p_drop: (pi - p) / pi,
        energy_index,
    })
}

pub struct GeneralMb {
    pub np: f64,
    pub elastic_term: f64,
    pub net_influx: f64,
    pub rhs: f64,
    pub denom: f64,
}

/// 综合驱动物质平衡通式（式 6.3.28）：
///   Np·[Bo + (Rp − Rs)·Bg] = N·Boi·{ (Bo−Boi)/Boi + (1+m)·cp·Δp/(1−Swc)
///      + (1+m)·Swc·cw·Δp/(1−Swc) + m·(Bg/Bgi − 1) + (Rsi − Rs)·Bg/Boi } + We + Winj·Bw − Wp·Bw
#[allow(clippy::too_many_arguments)]
pub fn general_mb(
    n: f64,
    boi: f64,
    bo: f64,
    bg: f64,
    bgi: f64,
    rp: f64,
    rs: f64,
    rsi: f64,
    m: f64,
    cp: f64,
    cw: f64,
    swc: f64,
    dp: f64,
    we: f64,
    wpbw: f64,
    winjbw: f64,
) -> Result<GeneralMb, String> {
    positive(n, "地质储量 N")?;
    positive(boi, "Boi")?;
    positive(bo, "Bo")?;
    positive(bg, "Bg")?;
    positive(bgi, "Bgi")?;
    nonneg(m, "气顶指数 m")?;
    nonneg(dp, "压降 Δp")?;
    nonneg(we, "水侵量 We")?;
    nonneg(wpbw, "Wp·Bw")?;
    nonneg(winjbw, "Winj·Bw")?;
    if !(0.0..1.0).contains(&swc) {
        return Err("束缚水饱和度 S_wc 须在 [0,1) 内".to_string());
    }
    let s_oi = 1.0 - swc;
    let bracket = (bo - boi) / boi
        + (1.0 + m) * cp * dp / s_oi
        + (1.0 + m) * swc * cw * dp / s_oi
        + m * (bg / bgi - 1.0)
        + (rsi - rs) * bg / boi;
    let elastic_term = n * boi * bracket;
    let net_influx = we + winjbw - wpbw;
    let rhs = elastic_term + net_influx;
    let denom = bo + (rp - rs) * bg;
    if denom <= 0.0 {
        return Err("分母 Bo + (Rp − Rs)·Bg 必须为正".to_string());
    }
    Ok(GeneralMb { np: rhs / denom, elastic_term, net_influx, rhs, denom })
}

pub struct Fetkovich {
    pub total: f64,
    pub steps: Vec<(f64, f64)>,
}

/// Fetkovich 离散水侵（式 6.6.37–6.6.43）：
///   ΔWe_i = (Wei/pi)·(p̄_{i−1} − p_i)·[1 − exp(−Je·pi·Δt_i/Wei)]，
///   p̄_i = pi·(1 − ΣΔWe/Wei)。Wei 为最大水侵量 Vw·ct·pi，Je 为水侵指数。
pub fn fetkovich_steps(wei: f64, pi: f64, p: &[f64], dt: &[f64], je: f64) -> Result<Fetkovich, String> {
    positive(wei, "最大水侵量 Wei")?;
    positive(pi, "原始压力 pi")?;
    positive(je, "水侵指数 Je")?;
    if p.len() != dt.len() || p.is_empty() {
        return Err("压力序列与时间间隔序列长度必须一致且非空".to_string());
    }
    let mut pbar = pi;
    let mut cum = 0.0;
    let mut steps = Vec::with_capacity(p.len());
    for i in 0..p.len() {
        if dt[i] <= 0.0 {
            return Err(format!("第 {} 阶段时间间隔 Δt ≤ 0", i + 1));
        }
        let dwe = wei / pi * (pbar - p[i]) * (1.0 - (-je * pi * dt[i] / wei).exp());
        cum += dwe;
        pbar = pi * (1.0 - cum / wei);
        steps.push((dwe, pbar));
    }
    Ok(Fetkovich { total: cum, steps })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indicator_ex6_1() {
        let npbo = [11310.0, 23055.0, 33060.0, 43790.0, 53360.0];
        let p = [33.31, 33.05, 32.83, 32.59, 32.38];
        let r = indicator_reserve(&npbo, &p, 33.56, 1.45, 0.0018, 0.0004, 0.0001, 0.25, 0).unwrap();
        assert!((r.c_eff - 0.00206667).abs() < 1e-7, "ceff={}", r.c_eff);
        assert!((r.c_c - 0.000266667).abs() < 1e-8, "cc={}", r.c_c);
        assert!((r.slope - 45208.4).abs() < 1.0, "slope={}", r.slope);
        assert!((r.n_reserve - 15086200.0).abs() < 50.0, "N={}", r.n_reserve);
    }

    #[test]
    fn indicator_ex6_2() {
        let npbo = [47700.0, 190000.0, 487400.0, 1063400.0, 1605000.0, 2509000.0, 3354000.0, 4186000.0, 5018000.0, 5759000.0, 6396000.0, 6916000.0];
        let p = [30.0, 29.3, 28.26, 26.9, 26.1, 25.4, 25.3, 25.4, 25.8, 26.3, 26.9, 27.6];
        let r = indicator_reserve(&npbo, &p, 30.2, 1.2, 0.0008, 0.0004, 0.0001, 0.25, 3).unwrap();
        assert!((r.slope - 244082.0).abs() < 2.0, "slope={}", r.slope);
        assert!((r.n_reserve - 190689000.0).abs() < 200.0, "N={}", r.n_reserve);
    }

    #[test]
    fn elastic_recovery_ex6_1() {
        let (gap, er) = elastic_recovery(1.45, 0.0020666667, 33.56, 25.0, 1.45).unwrap();
        assert!((gap - 8.56).abs() < 1e-9);
        assert!((er - 0.0176907).abs() < 1e-6, "ER={}", er);
    }

    #[test]
    fn water_drive_ex6_2() {
        let w = water_drive_state(190688941.39, 1.2, 0.0008, 0.0004, 0.0001, 0.25, 30.2, 27.6, 6916000.0, 247000.0, 1500000.0, 27.6, 20.0).unwrap();
        assert!((w.w_store - 6281390.0).abs() < 50.0, "W={}", w.w_store);
        assert!((w.we - 5028390.0).abs() < 50.0, "We={}", w.we);
        assert!((w.voidage - 5663000.0).abs() < 1.0);
        assert!((w.di_o - 0.066447).abs() < 1e-4, "DIo={}", w.di_o);
        assert!((w.di_c - 0.022149).abs() < 1e-4, "DIc={}", w.di_c);
        assert!((w.di_e - 0.701995).abs() < 1e-4, "DIe={}", w.di_e);
        assert!((w.di_inj - 0.209409).abs() < 1e-4, "DIinj={}", w.di_inj);
        assert!((w.r_cip - 0.209409).abs() < 1e-4);
        assert!((w.energy_index - 1.38).abs() < 1e-6);
    }

    #[test]
    fn general_mb_syn() {
        let g = general_mb(10_000_000.0, 1.2, 1.25, 0.008, 0.004, 140.0, 95.0, 120.0, 0.6, 0.0001, 0.0004, 0.25, 5.0, 2_000_000.0, 500_000.0, 1_000_000.0).unwrap();
        assert!((g.np - 7_593_540.0).abs() < 10.0, "Np={}", g.np);
        assert!((g.elastic_term - 9_725_600.0).abs() < 10.0);
        assert!((g.denom - 1.61).abs() < 1e-9);
    }

    #[test]
    fn fetkovich_syn() {
        let f = fetkovich_steps(7_500_000.0, 30.0, &[27.0, 25.0], &[500.0, 500.0], 20.0).unwrap();
        assert!((f.total - 77268.0).abs() < 1.0, "total={}", f.total);
        assert!((f.steps[0].0 - 29407.9).abs() < 1.0, "dWe1={}", f.steps[0].0);
        assert!((f.steps[1].0 - 47860.1).abs() < 1.0, "dWe2={}", f.steps[1].0);
        assert!((f.steps[0].1 - 29.8824).abs() < 1e-3, "pbar1={}", f.steps[0].1);
        assert!((f.steps[1].1 - 29.6909).abs() < 1e-3, "pbar2={}", f.steps[1].1);
    }
}
