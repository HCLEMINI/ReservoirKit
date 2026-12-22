//! 第 8 章 气井试井：二项式产能方程、指数式产能方程与绝对无阻流量 q_AOF。

use super::ch05::linfit;
use super::positive;

pub struct GasBinom {
    pub a: f64,
    pub b: f64,
    pub q_aof: f64,
    pub r2: f64,
}

/// 二项式产能方程（式 8.x）：(pe² − pwf²)/q = a + b·q。
/// 对 q 与 (pe²−pwf²)/q 线性回归得 a、b；q_AOF = [−a + √(a² + 4b·pe²)]/(2b)。
pub fn binomial_fit(q: &[f64], pwf: &[f64], pe: f64) -> Result<GasBinom, String> {
    positive(pe, "地层压力 pe")?;
    if q.len() != pwf.len() || q.len() < 2 {
        return Err("q 与 pwf 序列长度必须一致且不少于 2 点".to_string());
    }
    let mut ys = Vec::with_capacity(q.len());
    for i in 0..q.len() {
        positive(q[i], "产气量 q")?;
        let dp2 = pe * pe - pwf[i] * pwf[i];
        if dp2 <= 0.0 {
            return Err(format!("第 {} 点 pe²−pwf² ≤ 0，请检查压力数据", i + 1));
        }
        ys.push(dp2 / q[i]);
    }
    let (a, b, r2) = linfit(q, &ys)?;
    if a < 0.0 || b < 0.0 {
        return Err(format!("拟合得到负系数 a={:.4e}、b={:.4e}，数据不符合二项式产能方程", a, b));
    }
    let q_aof = if b > 0.0 {
        (-a + (a * a + 4.0 * b * pe * pe).sqrt()) / (2.0 * b)
    } else if a > 0.0 {
        pe * pe / a
    } else {
        return Err("a、b 不能同时为 0".to_string());
    };
    Ok(GasBinom { a, b, q_aof, r2 })
}

pub struct GasExp {
    pub c: f64,
    pub n: f64,
    pub q_aof: f64,
    pub r2: f64,
}

/// 指数式产能方程：q = C·(pe² − pwf²)^n；对 ln q ~ ln(pe²−pwf²) 回归得 C、n；
/// q_AOF = C·(pe²)^n。
pub fn exponential_fit(q: &[f64], pwf: &[f64], pe: f64) -> Result<GasExp, String> {
    positive(pe, "地层压力 pe")?;
    if q.len() != pwf.len() || q.len() < 2 {
        return Err("q 与 pwf 序列长度必须一致且不少于 2 点".to_string());
    }
    let mut xs = Vec::with_capacity(q.len());
    let mut ys = Vec::with_capacity(q.len());
    for i in 0..q.len() {
        positive(q[i], "产气量 q")?;
        let dp2 = pe * pe - pwf[i] * pwf[i];
        if dp2 <= 0.0 {
            return Err(format!("第 {} 点 pe²−pwf² ≤ 0，请检查压力数据", i + 1));
        }
        xs.push(dp2.ln());
        ys.push(q[i].ln());
    }
    let (ln_c, n, r2) = linfit(&xs, &ys)?;
    let c = ln_c.exp();
    if n <= 0.0 || n >= 1.0 {
        return Err(format!("指数式拟合得 n={:.4}（应接近 0.5~1），请检查试井数据", n));
    }
    let q_aof = c * (pe * pe).powf(n);
    Ok(GasExp { c, n, q_aof, r2 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deliverability_ex8_8() {
        let q = [12.14, 26.22, 44.01, 57.1];
        let pwf = [2.78, 2.72, 2.61, 2.5];
        let pe = 2.81;
        let bin = binomial_fit(&q, &pwf, pe).unwrap();
        assert!((bin.a - 0.00999228).abs() < 1e-6, "a={}", bin.a);
        assert!((bin.b - 0.000331867).abs() < 2e-8, "b={}", bin.b);
        assert!((bin.q_aof - 139.928).abs() < 0.05, "qAOF={}", bin.q_aof);
        let ex = exponential_fit(&q, &pwf, pe).unwrap();
        assert!((ex.c - 41.3324).abs() < 0.01, "C={}", ex.c);
        assert!((ex.n - 0.679702).abs() < 1e-4, "n={}", ex.n);
        assert!((ex.q_aof - 168.369).abs() < 0.05, "qAOF={}", ex.q_aof);
    }
}