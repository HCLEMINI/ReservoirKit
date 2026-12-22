//! 纯数值公式层：每个函数对应《油藏工程原理》（第三版）中的公式/方法，
//! 与 `methods/*.py` 参考脚本及教材例题数值一致。单元测试放在各模块底部。

pub mod ch01;
pub mod ch02;
pub mod ch03;
pub mod ch04;
pub mod ch05;
pub mod ch06;
pub mod ch07;
pub mod ch08;
pub mod ch09;
pub mod ch10;
pub mod ch11;
pub mod ch12;

/// 有限性检查：返回 Err 而非 NaN/inf 泄漏到界面。
pub fn finite(v: f64, what: &str) -> Result<f64, String> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(format!("{what} 计算结果不是有限数，请检查是否除以 0 或超出定义域"))
    }
}

/// 要求 v > 0。
pub fn positive(v: f64, name: &str) -> Result<f64, String> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(format!("{} 必须大于 0（当前 {}）", name, v))
    }
}

/// 要求 v >= 0。
pub fn nonneg(v: f64, name: &str) -> Result<f64, String> {
    if v.is_finite() && v >= 0.0 {
        Ok(v)
    } else {
        Err(format!("{} 不能为负（当前 {}）", name, v))
    }
}

/// 要求 0 <= v <= 1。
pub fn fraction(v: f64, name: &str) -> Result<f64, String> {
    if v.is_finite() && (0.0..=1.0).contains(&v) {
        Ok(v)
    } else {
        Err(format!("{} 必须在 0~1 之间的小数（当前 {}）", name, v))
    }
}



