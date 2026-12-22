//! 第 10 章 水驱油藏：分流率曲线、Welge 切线法前缘、驱替效率、甲型水驱曲线分析。
//!
//! 甲型水驱曲线：ln Wp = a + b·Np（Wp、Np 同用 10⁴t，Wp>0）。
//! 由教材推导：N_w = 17.25/b（水驱控制储量），c = a + ln b，d = 17.25（按水驱控制储量标定），
//! f_w = 1/[1 + e^(−(c + d·R_o))]，R_o = [ln(f_w/(1−f_w)) − c]/d，含水上升率 df_w/dR_o = d·f_w·(1−f_w)。

use super::ch05::linfit;

/// Leverett 分流率：f_w = 1/[1 + (μ_w/μ_o)(k_ro/k_rw)]。
pub fn fractional_flow(kro: f64, krw: f64, mu_o: f64, mu_w: f64) -> Result<f64, String> {
    if mu_o <= 0.0 || mu_w <= 0.0 {
        return Err("油水黏度必须大于 0".to_string());
    }
    if kro < 0.0 || krw < 0.0 {
        return Err("相对渗透率不能为负".to_string());
    }
    if krw == 0.0 {
        return if kro > 0.0 { Ok(0.0) } else { Err("k_ro 与 k_rw 不能同时为 0".to_string()) };
    }
    if kro == 0.0 {
        return Ok(1.0);
    }
    Ok(1.0 / (1.0 + (mu_w / mu_o) * (kro / krw)))
}

/// 对相渗表逐点计算分流率曲线。
pub fn fractional_flow_curve(sw: &[f64], kro: &[f64], krw: &[f64], mu_o: f64, mu_w: f64) -> Result<Vec<f64>, String> {
    if sw.len() != kro.len() || sw.len() != krw.len() || sw.len() < 2 {
        return Err("Sw、k_ro、k_rw 三列长度必须一致且不少于 2 个节点".to_string());
    }
    let mut out = Vec::with_capacity(sw.len());
    for i in 0..sw.len() {
        out.push(fractional_flow(kro[i], krw[i], mu_o, mu_w)?);
    }
    Ok(out)
}

/// Fritsch–Carlson 单调三次 Hermite 插值（PCHIP）：返回 (节点斜率)。
fn pchip_slopes(x: &[f64], y: &[f64]) -> Result<Vec<f64>, String> {
    let n = x.len();
    if n < 2 || y.len() != n {
        return Err("插值至少需要 2 个节点".to_string());
    }
    let mut h = Vec::with_capacity(n - 1);
    let mut delta = Vec::with_capacity(n - 1);
    for i in 0..n - 1 {
        let hi = x[i + 1] - x[i];
        if hi <= 0.0 {
            return Err("Sw 节点必须严格递增".to_string());
        }
        h.push(hi);
        delta.push((y[i + 1] - y[i]) / hi);
    }
    if n == 2 {
        return Ok(vec![delta[0], delta[0]]);
    }
    let edge = |h0: f64, h1: f64, del0: f64, del1: f64| -> f64 {
        let v = ((2.0 * h0 + h1) * del0 - h0 * del1) / (h0 + h1);
        if v * del0 <= 0.0 {
            0.0
        } else if del0 * del1 <= 0.0 && v.abs() > 3.0 * del0.abs() {
            3.0 * del0
        } else {
            v
        }
    };
    let mut d = vec![0.0; n];
    d[0] = edge(h[0], h[1], delta[0], delta[1]);
    d[n - 1] = edge(h[n - 2], h[n - 3], delta[n - 2], delta[n - 3]);
    for i in 1..n - 1 {
        if delta[i - 1] * delta[i] <= 0.0 {
            d[i] = 0.0;
        } else {
            let w1 = 2.0 * h[i] + h[i - 1];
            let w2 = h[i] + 2.0 * h[i - 1];
            d[i] = (w1 + w2) / (w1 / delta[i - 1] + w2 / delta[i]);
        }
    }
    Ok(d)
}

fn pchip_eval(x: &[f64], y: &[f64], d: &[f64], xq: f64) -> (f64, f64) {
    let n = x.len();
    let mut i = if xq <= x[0] {
        0
    } else if xq >= x[n - 1] {
        n - 2
    } else {
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if x[mid] <= xq {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    };
    if i > n - 2 {
        i = n - 2;
    }
    let h = x[i + 1] - x[i];
    let t = (xq - x[i]) / h;
    let t2 = t * t;
    let t3 = t2 * t;
    let (h00, h10, h01, h11) = (2.0 * t3 - 3.0 * t2 + 1.0, t3 - 2.0 * t2 + t, -2.0 * t3 + 3.0 * t2, t3 - t2);
    let val = h00 * y[i] + h10 * h * d[i] + h01 * y[i + 1] + h11 * h * d[i + 1];
    let (dh00, dh10, dh01, dh11) = (6.0 * t2 - 6.0 * t, 3.0 * t2 - 4.0 * t + 1.0, -6.0 * t2 + 6.0 * t, 3.0 * t2 - 2.0 * t);
    let der = (dh00 * y[i] + dh10 * h * d[i] + dh01 * y[i + 1] + dh11 * h * d[i + 1]) / h;
    (val, der)
}

pub struct WelgeOut {
    pub swf: f64,
    pub fwf: f64,
    pub fw_prime: f64,
    pub t_d_bt: f64,
    pub s_wbar: f64,
    pub ro_bt: f64,
}

/// Welge 切线法：过 (S_wc, 0) 作 f_w(S_w) 曲线的切线，切点即前缘饱和度 S_wf；
/// 切线斜率 = f_w'(S_wf) = 1/t_D_bt；前缘平均含水饱和度 S̄_w = S_wc + t_D_bt；
/// 无水采出程度 R_o = t_D_bt/(1 − S_wc)。
pub fn welge_front(sw: &[f64], fw_nodes: &[f64], swc: f64) -> Result<WelgeOut, String> {
    if sw.len() != fw_nodes.len() || sw.len() < 2 {
        return Err("Sw 与 f_w 节点长度必须一致且不少于 2 个".to_string());
    }
    if swc < sw[0] || swc >= sw[sw.len() - 1] {
        return Err("束缚水饱和度 Swc 必须位于相渗表饱和度范围内".to_string());
    }
    let d = pchip_slopes(sw, fw_nodes)?;
    let secant = |s: f64| -> f64 { pchip_eval(sw, fw_nodes, &d, s).0 / (s - swc) };
    let smax = sw[sw.len() - 1];
    let n_grid = 4000usize;
    let mut best_s = swc;
    let mut best_val = -1.0_f64;
    for k in 1..=n_grid {
        let s = swc + (smax - swc) * k as f64 / (n_grid as f64 + 1.0);
        let val = secant(s);
        if val > best_val {
            best_val = val;
            best_s = s;
        }
    }
    let step = (smax - swc) / 200.0;
    let mut a = (swc + 1e-12).max(best_s - step);
    let mut b = smax.min(best_s + step);
    let gr = (5.0_f64.sqrt() - 1.0) / 2.0;
    let mut c = b - gr * (b - a);
    let mut dpt = a + gr * (b - a);
    for _ in 0..200 {
        if secant(c) > secant(dpt) {
            b = dpt;
            dpt = c;
            c = b - gr * (b - a);
        } else {
            a = c;
            c = dpt;
            dpt = a + gr * (b - a);
        }
    }
    let s_star = 0.5 * (a + b);
    let (f_star, fp_star) = pchip_eval(sw, fw_nodes, &d, s_star);
    if fp_star <= 0.0 {
        return Err("切点导数非正：相渗表可能非单调（含水率应随 Sw 单调增大）".to_string());
    }
    let t_d_bt = 1.0 / fp_star;
    let s_wbar = swc + t_d_bt;
    let ro_bt = t_d_bt / (1.0 - swc);
    Ok(WelgeOut { swf: s_star, fwf: f_star, fw_prime: fp_star, t_d_bt, s_wbar, ro_bt })
}

/// 驱替效率 E_d = (1 − S_wc − S_or)/(1 − S_wc)。
pub fn displacement_efficiency(s_wc: f64, s_or: f64) -> Result<f64, String> {
    if !(0.0..1.0).contains(&s_wc) || !(0.0..1.0).contains(&s_or) || s_wc + s_or >= 1.0 {
        return Err("饱和度须满足 0 ≤ Swc, Sor < 1 且 Swc + Sor < 1".to_string());
    }
    Ok((1.0 - s_wc - s_or) / (1.0 - s_wc))
}

pub struct TypeA {
    pub a: f64,
    pub b: f64,
    pub r2: f64,
    pub n_points: usize,
    pub n_w: f64,
    pub c: f64,
    pub d: f64,
    pub e_r: f64,
    pub n_r: f64,
    pub ro_at_fw50: f64,
    pub max_rise_rate: f64,
}

/// 甲型水驱曲线分析：对 ln Wp ~ Np 线性回归得 a、b；
/// N_w = 17.25/b；c = a + ln b；d = 17.25；
/// E_R = [ln(f_w,lim/(1−f_w,lim)) − c]/d；N_R = N_w·E_R；R_o(fw=50%) = −c/d；
/// 含水上升率峰值（fw=50%）= d/4。
pub fn type_a_analysis(np: &[f64], wp: &[f64], fw_lim: f64) -> Result<TypeA, String> {
    if np.len() != wp.len() || np.len() < 2 {
        return Err("Np 与 Wp 序列长度必须一致且不少于 2 点".to_string());
    }
    if !(0.0 < fw_lim && fw_lim < 1.0) {
        return Err("极限含水率 fw_lim 须在 (0,1) 内（如 0.98）".to_string());
    }
    let mut ys = Vec::with_capacity(wp.len());
    for (i, &w) in wp.iter().enumerate() {
        if w <= 0.0 {
            return Err(format!("第 {} 点累产水量 Wp ≤ 0，甲型曲线要求 Wp > 0", i + 1));
        }
        ys.push(w.ln());
    }
    let (a, b, r2) = linfit(np, &ys)?;
    if b <= 0.0 {
        return Err(format!("斜率 b={:.5} ≤ 0，数据不符合甲型水驱曲线（Wp 应随 Np 指数增长）", b));
    }
    let n_w = 17.25 / b;
    let c = a + b.ln();
    let d = 17.25;
    let e_r = (((fw_lim / (1.0 - fw_lim)).ln() - c) / d).clamp(0.0, 1.0);
    let ro50 = -c / d;
    Ok(TypeA {
        a,
        b,
        r2,
        n_points: np.len(),
        n_w,
        c,
        d,
        e_r,
        n_r: n_w * e_r,
        ro_at_fw50: ro50,
        max_rise_rate: d * 0.25,
    })
}

/// 甲型曲线预测：给定采出程度 R_o，f_w = 1/(1 + e^(−(c + d·R_o)))。
pub fn type_a_fw(ro: f64, c: f64, d: f64) -> Result<f64, String> {
    if d <= 0.0 {
        return Err("d 必须大于 0".to_string());
    }
    Ok(1.0 / (1.0 + (-(c + d * ro)).exp()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SW: [f64; 8] = [0.3, 0.35, 0.43, 0.52, 0.6, 0.65, 0.7, 0.75];
    const KRO: [f64; 8] = [1.0, 0.74, 0.45, 0.25, 0.13, 0.07, 0.03, 0.0];
    const KRW: [f64; 8] = [0.0, 0.008, 0.038, 0.08, 0.13, 0.18, 0.23, 0.3];

    #[test]
    fn fw_curve_ex10_1() {
        let fw = fractional_flow_curve(&SW, &KRO, &KRW, 10.0, 1.0).unwrap();
        let expect = [0.0, 0.097561, 0.457831, 0.761905, 0.909091, 0.962567, 0.987124, 1.0];
        for i in 0..8 {
            assert!((fw[i] - expect[i]).abs() < 1e-4, "i={i} fw={} exp={}", fw[i], expect[i]);
        }
    }

    #[test]
    fn welge_ex10_1() {
        let fw = fractional_flow_curve(&SW, &KRO, &KRW, 10.0, 1.0).unwrap();
        let w = welge_front(&SW, &fw, 0.3).unwrap();
        assert!((w.swf - 0.470268).abs() < 2e-3, "swf={}", w.swf);
        assert!((w.fwf - 0.609997).abs() < 2e-3, "fwf={}", w.fwf);
        assert!((w.fw_prime - 3.58257).abs() < 1e-2, "fw'={}", w.fw_prime);
        assert!((w.t_d_bt - 0.279129).abs() < 2e-3, "tD={}", w.t_d_bt);
        assert!((w.ro_bt - 0.398756).abs() < 2e-3, "Ro={}", w.ro_bt);
    }

    #[test]
    fn ed_ex10_1() {
        assert!((displacement_efficiency(0.3, 0.25).unwrap() - 0.642857).abs() < 1e-5);
    }

    #[test]
    fn type_a_ex10_15() {
        let np = [341.0, 388.0, 420.0, 443.0, 463.0, 483.0, 500.0];
        let wp = [413.0, 611.0, 801.0, 973.0, 1151.0, 1357.0, 1600.0];
        let t = type_a_analysis(&np, &wp, 0.98).unwrap();
        assert!((t.a - 3.13171).abs() < 1e-3, "a={}", t.a);
        assert!((t.b - 0.00846675).abs() < 1e-5, "b={}", t.b);
        assert!((t.n_w - 2037.38).abs() < 0.5, "Nw={}", t.n_w);
        assert!((t.c - (-1.6399)).abs() < 1e-3, "c={}", t.c);
        assert!((t.e_r - 0.320679).abs() < 1e-3, "ER={}", t.e_r);
        assert!((t.n_r - 653.346).abs() < 0.5, "NR={}", t.n_r);
        let fw20 = type_a_fw(0.2, t.c, t.d).unwrap();
        assert!((fw20 - 0.859374).abs() < 1e-3, "fw={}", fw20);
        assert!((t.max_rise_rate - 4.3125).abs() < 1e-3);
    }
}