//! 计算器规格表：工具元数据、输入字段、教材范例与计算入口。
//! 每个章节一个子模块，`all()` 在首次调用时汇总为静态切片。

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
pub mod formula_assets;

use std::sync::OnceLock;

use crate::model::CalcOut;

pub struct FieldSpec {
    /// 字段键（与范例 pairs 的键对应）
    pub key: &'static str,
    /// 简短中文标签（≤6 字为佳）
    pub label: &'static str,
    /// 单位（显示在标签右侧）
    pub unit: &'static str,
    /// 默认值字符串
    pub default: &'static str,
}

pub struct ExamplePreset {
    pub title: &'static str,
    /// 教材出处（例/习题编号）
    pub source: &'static str,
    /// 教材答案对照说明
    pub expect: &'static str,
    /// (字段 key, 数值字符串)
    pub pairs: &'static [(&'static str, &'static str)],
}

pub struct ToolSpec {
    pub id: &'static str,
    /// 侧栏章节分组（如 "第9章 产量递减规律"）
    pub chapter: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    /// 对应油气田开发岗位职责标签
    pub duty: &'static str,
    /// 核心公式（1–3 行）
    pub formulas: &'static [&'static str],
    /// 适用条件 / 符号 / 易错点
    pub notes: &'static str,
    pub fields: &'static [FieldSpec],
    pub examples: &'static [ExamplePreset],
    /// 输入按 fields 顺序；返回结果视图
    pub run: fn(&[String]) -> Result<CalcOut, String>,
}

/// 汇总全部章节工具（启动时初始化一次；之后只读引用）。
pub fn tools() -> &'static [ToolSpec] {
    static ALL: OnceLock<Vec<ToolSpec>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<ToolSpec> = Vec::new();
        v.extend(ch01::tools());
        v.extend(ch02::tools());
        v.extend(ch03::tools());
        v.extend(ch04::tools());
        v.extend(ch05::tools());
        v.extend(ch06::tools());
        v.extend(ch07::tools());
        v.extend(ch08::tools());
        v.extend(ch09::tools());
        v.extend(ch10::tools());
        v.extend(ch11::tools());
        v.extend(ch12::tools());
        v
    })
}

/// 校验输入个数（防御性检查）。
pub fn arity(vals: &[String], n: usize) -> Result<(), String> {
    if vals.len() < n {
        Err(format!("内部错误：需要 {} 个参数，收到 {}", n, vals.len()))
    } else {
        Ok(())
    }
}

/// 把一组单值字段解析为 f64（出错时带字段名）。
pub fn nums(vals: &[String], labels: &[&str]) -> Result<Vec<f64>, String> {
    let mut out = Vec::with_capacity(vals.len().min(labels.len()));
    for (i, raw) in vals.iter().enumerate() {
        let name = labels.get(i).copied().unwrap_or("参数");
        match crate::model::parse_num(raw) {
            Ok(v) => out.push(v),
            Err(e) => return Err(format!("{}：{}", name, e)),
        }
    }
    Ok(out)
}

/// 解析逗号/空白/分号分隔的数字列表。
pub fn list(raw: &str, name: &str) -> Result<Vec<f64>, String> {
    let mut out: Vec<f64> = Vec::new();
    for tok in raw.split(|c: char| c == ',' || c == '\u{FF0C}' || c == ';' || c == '\u{FF1B}' || c.is_whitespace()) {
        let t = tok.trim();
        if t.is_empty() {
            continue;
        }
        match t.parse::<f64>() {
            Ok(v) if v.is_finite() => out.push(v),
            _ => return Err(format!("{}：「{}」不是有效数字（请用逗号分隔）", name, t)),
        }
    }
    if out.is_empty() {
        return Err(format!("{}：请输入至少一个数字（逗号分隔）", name));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 回归门禁：每个工具按默认值可算出结果；每个教材范例按 pairs 覆盖后也可算出结果。
    #[test]
    fn all_tools_defaults_and_examples() {
        let mut n_tools = 0usize;
        let mut n_examples = 0usize;
        for t in tools() {
            n_tools += 1;
            assert!(!t.fields.is_empty(), "工具 {} 没有输入字段", t.title);
            assert!(!t.formulas.is_empty(), "工具 {} 没有公式说明", t.title);
            assert!(!t.examples.is_empty(), "工具 {} 没有教材范例", t.title);
            let base: Vec<String> = t.fields.iter().map(|f| f.default.to_string()).collect();
            if let Err(e) = (t.run)(&base) {
                panic!("工具 {}/{} 默认参数计算失败：{}", t.chapter, t.title, e);
            }
            for ex in t.examples {
                let mut raw = base.clone();
                for (k, v) in ex.pairs {
                    let idx = t.fields.iter().position(|f| f.key == *k).unwrap_or_else(|| {
                        panic!("工具 {} 范例「{}」引用了不存在的字段 {}", t.title, ex.title, k)
                    });
                    raw[idx] = v.to_string();
                }
                n_examples += 1;
                if let Err(e) = (t.run)(&raw) {
                    panic!("工具 {}/{} 范例「{}」计算失败：{}", t.chapter, t.title, ex.title, e);
                }
            }
        }
        eprintln!("tools={} examples={}", n_tools, n_examples);
        assert!(n_tools >= 40, "工具数量异常少: {}", n_tools);
        assert!(n_examples >= 45, "范例数量异常少: {}", n_examples);
    }

    #[test]
    fn tool_ids_unique() {
        let mut ids: Vec<&str> = tools().iter().map(|t| t.id).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len(), "存在重复的 tool id");
    }

    /// 每个工具的每条 LaTeX 公式都必须有对应的 SVG 资源（内嵌自 assets/formulas）。
    #[test]
    fn formula_assets_cover_all_tools() {
        let mut n = 0usize;
        for t in tools() {
            for i in 0..t.formulas.len() {
                let svg = formula_assets::formula_svg(t.id, i)
                    .unwrap_or_else(|| panic!("缺少公式 SVG：{}#{i}（重跑 scripts/build_formula_svgs.py）", t.id));
                assert!(svg.windows(4).any(|w| w == b"<svg"), "{}#{i} 不是有效 SVG", t.id);
                assert!(svg.windows(9).any(|w| w == b"viewBox='"), "{}#{i} 缺少 viewBox", t.id);
                n += 1;
            }
        }
        eprintln!("formula svgs = {n}");
        assert!(n >= 90, "公式 SVG 数量异常少: {n}");
    }
}





