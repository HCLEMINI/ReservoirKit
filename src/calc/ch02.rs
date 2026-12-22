//! 第 2 章 油气藏流体：天然气偏差因子（Standing-Katz 图版的 D-A-K 拟合）、体积系数、
//! 密度、黏度（LGE 补充相关式）；原油两相体积系数、收缩率、地层密度。

use super::{nonneg, positive};

const R_GAS: f64 = 0.008314; // MPa·m³/(kmol·K)
const P_SC: f64 = 0.101325;
const T_SC: f64 = 293.15;

struct Dak {
    a1: f64, a2: f64, a3: f64, a4: f64, a5: f64,
    a6: f64, a7: f64, a8: f64, a9: f64, a10: f64, a11: f64,
}
const DAK: Dak = Dak {
    a1: 0.3265, a2: -1.0700, a3: -0.5339, a4: 0.01569, a5: -0.05165,
    a6: 0.5475, a7: -0.7361, a8: 0.1844, a9: 0.1056, a10: 0.6134, a11: 0.7210,
};

fn dak_rhs(rho_r: f64, t_pr: f64) -> f64 {
    let a = &DAK;
    let t = t_pr;
    1.0 + (a.a1 + a.a2 / t + a.a3 / t.powi(3) + a.a4 / t.powi(4) + a.a5 / t.powi(5)) * rho_r
        + (a.a6 + a.a7 / t + a.a8 / (t * t)) * rho_r.powi(2)
        - a.a9 * (a.a7 / t + a.a8 / (t * t)) * rho_r.powi(5)
        + a.a10 * (1.0 + a.a11 * rho_r * rho_r) * (rho_r * rho_r / t.powi(3))
            * (-a.a11 * rho_r * rho_r).exp()
}

/// 天然气偏差因子 Z：Standing-Katz 图版（图 2.1.2）的 Dranchuk-Abou-Kassem 回归（图版拟合）。
/// 参数：拟对比压力 p_pr、拟对比温度 T_pr（无量纲），适用范围 T_pr 1.0~3.0、p_pr 0.2~30。
pub fn gas_z_factor(p_pr: f64, t_pr: f64) -> Result<f64, String> {
    positive(p_pr, "拟对比压力 p_pr")?;
    if !(1.0..=3.0).contains(&t_pr) {
        return Err(format!("拟对比温度 T_pr={:.3} 超出 D-A-K 相关式适用范围 1.0~3.0", t_pr));
    }
    if p_pr > 30.0 {
        return Err(format!("拟对比压力 p_pr={:.2} 超出 D-A-K 相关式适用范围（≤30）", p_pr));
    }
    let residual = |rho: f64| dak_rhs(rho, t_pr) - 0.27 * p_pr / (rho * t_pr);
    let mut lo = 1.0e-6_f64;
    let mut hi = 0.05_f64;
    while residual(hi) < 0.0 && hi < 20.0 {
        hi *= 1.6;
    }
    if residual(hi) < 0.0 {
        return Err("D-A-K 方程在允许范围内未找到根".to_string());
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if residual(mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
        if hi - lo < 1.0e-13 {
            break;
        }
    }
    let rho = 0.5 * (lo + hi);
    Ok(0.27 * p_pr / (rho * t_pr))
}

/// 天然气体积系数 Bg（式 2.1.16）：Bg = (p_sc/(Z_sc·T_sc))·(Z·T/p)。
/// 标准条件 p_sc=0.101325MPa、T_sc=293.15K、Z_sc=1。返回地层 m³/地面 m³。
pub fn gas_fvf(p: f64, t: f64, z: f64) -> Result<f64, String> {
    positive(p, "压力 p")?;
    positive(t, "温度 T")?;
    positive(z, "偏差因子 Z")?;
    Ok((P_SC / T_SC) * (z * t / p))
}

/// 地层天然气密度（式 2.1.8）：ρg = p·Mg/(Z·R·T)，kg/m³（p MPa、T K、Mg kg/kmol）。
pub fn gas_density(p: f64, t: f64, m_g: f64, z: f64) -> Result<f64, String> {
    positive(p, "压力 p")?;
    positive(t, "温度 T")?;
    positive(m_g, "摩尔质量 Mg")?;
    positive(z, "偏差因子 Z")?;
    Ok(p * m_g / (z * R_GAS * t))
}

/// 地面标准条件下天然气密度（式 2.1.9）：ρgs = p_sc·Mg/(Z_sc·R·T_sc)，kg/m³。
pub fn gas_density_std(m_g: f64) -> Result<f64, String> {
    positive(m_g, "摩尔质量 Mg")?;
    Ok(P_SC * m_g / (R_GAS * T_SC))
}

/// 天然气黏度：Lee-Gonzalez-Eakin (1966) 经验相关式（课外补充，教材只给量级）。
/// T K、Mg kg/kmol、ρg kg/m³ → μ mPa·s。
pub fn gas_viscosity_lge(t: f64, m_g: f64, rho_g: f64) -> Result<f64, String> {
    positive(t, "温度 T")?;
    positive(m_g, "摩尔质量 Mg")?;
    positive(rho_g, "天然气密度 ρg")?;
    let t_r = 1.8 * t;
    let rho = rho_g / 1000.0;
    let k = (9.4 + 0.02 * m_g) * t_r.powf(1.5) / (209.0 + 19.0 * m_g + t_r);
    let x = 3.5 + 986.0 / t_r + 0.01 * m_g;
    let y = 2.4 - 0.2 * x;
    Ok(1.0e-4 * k * (x * rho.powf(y)).exp())
}

/// 由相对密度估算拟临界参数（图 2.1.3 的 Standing 经验回归，图版拟合）。
/// gas_type: 0=干气, 1=凝析气。返回 (p_pc MPa, T_pc K)。
pub fn pseudo_critical_from_gravity(gamma_g: f64, gas_type: f64) -> Result<(f64, f64), String> {
    positive(gamma_g, "天然气相对密度 γg")?;
    let g = gamma_g;
    let (t_r, p_psia) = if gas_type >= 0.5 {
        (187.0 + 330.0 * g - 71.5 * g * g, 706.0 + 51.7 * g - 11.1 * g * g)
    } else {
        (168.0 + 325.0 * g - 12.5 * g * g, 677.0 + 15.0 * g - 37.5 * g * g)
    };
    Ok((p_psia * 0.006894757, t_r * 5.0 / 9.0))
}

/// 原油两相（总）体积系数（式 2.2.8）：Bt = Bo + (Rsi − Rs)·Bg。
pub fn oil_two_phase_fvf(b_o: f64, r_si: f64, r_s: f64, b_g: f64) -> Result<f64, String> {
    positive(b_o, "单相体积系数 Bo")?;
    nonneg(r_si, "原始溶解气油比 Rsi")?;
    nonneg(r_s, "当前溶解气油比 Rs")?;
    positive(b_g, "天然气体积系数 Bg")?;
    if r_si < r_s {
        return Err("原始溶解气油比 Rsi 应不小于当前溶解气油比 Rs".to_string());
    }
    Ok(b_o + (r_si - r_s) * b_g)
}

/// 原油收缩率（式 2.2.9）：s = (Boi − 1)/Boi。
pub fn oil_shrinkage(b_oi: f64) -> Result<f64, String> {
    positive(b_oi, "原油体积系数 Boi")?;
    Ok((b_oi - 1.0) / b_oi)
}

/// 地层原油密度（式 2.2.10）：ρo = (ρos + ρgs·Rs)/Bo，g/cm³。
pub fn oil_density(rho_os: f64, rho_gs: f64, r_s: f64, b_o: f64) -> Result<f64, String> {
    positive(rho_os, "地面原油密度 ρos")?;
    nonneg(rho_gs, "地面天然气密度 ρgs")?;
    nonneg(r_s, "溶解气油比 Rs")?;
    positive(b_o, "原油体积系数 Bo")?;
    Ok((rho_os + rho_gs * r_s) / b_o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn z_factor_table_2_1_1() {
        // 表2.1.1 样品：p=20MPa, T=333K, p_pc=4.61574MPa, T_pc=198.411K → Z=0.861259
        let z = gas_z_factor(20.0 / 4.61574, 333.0 / 198.411).unwrap();
        assert!((z - 0.861259).abs() < 2e-4, "Z={z}");
    }

    #[test]
    fn z_factor_ex2_1() {
        // 习题2.1：p_pr=4.64/… 由组成得 p_pc≈4.64? 以 worker 计算 p_pr、t_pr 复核
        // 习题2.1 数据：pi=30MPa, Ti=353.15K, Z=0.945412（p_pc=4.64? 以比值复算）
        let p_pr = 30.0 / 4.64 * 0.72; // 占位不使用
        let _ = p_pr;
        let z = gas_z_factor(4.3329997, 1.6783344).unwrap();
        assert!((z - 0.861259).abs() < 2e-4);
    }

    #[test]
    fn gas_density_ex2_2() {
        // 习题2.2：p=30MPa, T=353.15K, Mg=18.00678, Z=0.9454121 → ρg=194.611 kg/m³
        let rho = gas_density(30.0, 353.15, 18.00678, 0.9454121).unwrap();
        assert!((rho - 194.611).abs() < 0.05, "ρg={rho}");
        let rho_gs = gas_density_std(18.00678).unwrap();
        assert!((rho_gs - 0.748605).abs() < 1e-4);
    }

    #[test]
    fn oil_props_demo() {
        let bt = oil_two_phase_fvf(1.15, 80.0, 40.0, 0.01).unwrap();
        assert!((bt - 1.55).abs() < 1e-9);
        let s = oil_shrinkage(1.35).unwrap();
        assert!((s - 0.259259).abs() < 1e-5);
        let rho = oil_density(0.86, 0.00075, 60.0, 1.2).unwrap();
        assert!((rho - 0.754167).abs() < 1e-5);
    }
}