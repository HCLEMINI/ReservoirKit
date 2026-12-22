# -*- coding: utf-8 -*-
"""把 src/tools/chXX.rs 里的 LaTeX 公式批量排版成 SVG，并生成内嵌资源表。

流程：解析 Rust 源码里的 `formulas: &[ r#"..."#, ... ]` →
      生成一份多页 LaTeX（preview 宏包 tightpage）→ xelatex -no-pdf 编译一次 →
      dvisvgm 逐页导出透明底矢量 SVG（字形全部转 path，不依赖运行时字体）→
      把根节点的 width/height 改写为逻辑像素（超宽公式等比缩到 MAX_W）→
      写入 assets/formulas/*.svg 与 src/tools/formula_assets.rs。

用法（在项目根或任意目录）：
    python -X utf8 scripts/build_formula_svgs.py
依赖：xelatex、dvisvgm、Microsoft YaHei 字体（中文注释用）。
"""
from __future__ import annotations

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
TOOLS_DIR = ROOT / "src" / "tools"
OUT_DIR = ROOT / "assets" / "formulas"
RS_OUT = TOOLS_DIR / "formula_assets.rs"
BUILD_DIR = pathlib.Path(tempfile.gettempdir()) / "reservoirkit-formula-gen"

COLOR = "123B52"      # 主题公式色（深青蓝）
PX_PER_PT = 1.25      # 11pt 西文正文 → 约 13.75 逻辑 px
MAX_W = 440.0         # 公式卡片内容区约 450 逻辑 px


def collect() -> list[tuple[str, int, str]]:
    items: list[tuple[str, int, str]] = []
    for i in range(1, 13):
        path = TOOLS_DIR / f"ch{i:02d}.rs"
        src = path.read_text(encoding="utf-8")
        for block in src.split("ToolSpec {")[1:]:
            m = re.search(r'id:\s*"([^"]+)"', block)
            if not m:
                continue
            tid = m.group(1)
            fm = re.search(r"formulas:\s*&\[(.*?)\],\s*\n\s*notes:", block, re.S)
            if not fm:
                raise SystemExit(f"未找到 formulas 块: {tid}")
            texs = re.findall(r'r#"(.*?)"#', fm.group(1), re.S)
            if not texs:
                raise SystemExit(f"formulas 为空或不是 r#\"...\"# 形式: {tid}")
            for k, t in enumerate(texs):
                items.append((tid, k, t))
    return items


def build_tex(items: list[tuple[str, int, str]]) -> str:
    body = []
    for tid, k, tex in items:
        body.append("\\begin{preview}\n")
        body.append(f"\\color[HTML]{{{COLOR}}}$\\displaystyle {tex}$\n")
        body.append("\\end{preview}\n")
    return (
        "\\documentclass[11pt]{article}\n"
        "\\usepackage{amsmath,amssymb}\n"
        "\\usepackage{xcolor}\n"
        "\\usepackage{xeCJK}\n"
        "\\setCJKmainfont{Microsoft YaHei}\n"
        "\\usepackage[active,tightpage]{preview}\n"
        "\\setlength\\PreviewBorder{1pt}\n"
        "\\pagestyle{empty}\n"
        "\\begin{document}\n"
        + "".join(body)
        + "\\end{document}\n"
    )


HEADER_RE = re.compile(
    r"width='([0-9.]+)pt'\s+height='([0-9.]+)pt'\s+viewBox='([^']+)'"
)


def rewrite_svg(src: str) -> tuple[str, float, float, float, float]:
    """返回 (新 SVG, 原始宽px, 原始高px, 最终宽px, 最终高px)。"""
    m = HEADER_RE.search(src)
    if not m:
        raise SystemExit("SVG 根节点缺少 width/height/pt 信息")
    w_pt, h_pt, viewbox = float(m.group(1)), float(m.group(2)), m.group(3)
    w0, h0 = w_pt * PX_PER_PT, h_pt * PX_PER_PT
    w, h = w0, h0
    if w > MAX_W:
        h *= MAX_W / w
        w = MAX_W
    w, h = round(w, 2), round(h, 2)
    new_head = f"width='{w}px' height='{h}px' viewBox='{viewbox}'"
    out = src[: m.start()] + new_head + src[m.end():]
    return out, w0, h0, w, h


def main() -> None:
    items = collect()
    print(f"tools formulas: {len(items)}")

    if BUILD_DIR.exists():
        shutil.rmtree(BUILD_DIR)
    BUILD_DIR.mkdir(parents=True)
    tex_path = BUILD_DIR / "formulas.tex"
    tex_path.write_text(build_tex(items), encoding="utf-8")

    r = subprocess.run(
        ["xelatex", "-no-pdf", "-interaction=nonstopmode", "-halt-on-error", "formulas.tex"],
        cwd=BUILD_DIR, capture_output=True, text=True, encoding="utf-8", errors="replace",
    )
    if r.returncode != 0:
        print(r.stdout[-4000:])
        print(r.stderr[-2000:])
        raise SystemExit("xelatex 编译失败")
    xdv = BUILD_DIR / "formulas.xdv"
    if not xdv.exists():
        raise SystemExit("未生成 formulas.xdv")

    if OUT_DIR.exists():
        shutil.rmtree(OUT_DIR)
    OUT_DIR.mkdir(parents=True)

    rows = []
    for page, (tid, k, tex) in enumerate(items, start=1):
        out_svg = BUILD_DIR / f"p{page:03d}.svg"
        rr = subprocess.run(
            ["dvisvgm", "--no-fonts", "--exact", f"--page={page}", f"--output={out_svg}", str(xdv)],
            cwd=BUILD_DIR, capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
        if rr.returncode != 0 or not out_svg.exists():
            print(rr.stdout[-2000:], rr.stderr[-2000:])
            raise SystemExit(f"dvisvgm 失败 page={page} {tid}#{k}")
        raw = out_svg.read_text(encoding="utf-8")
        svg, w0, h0, w, h = rewrite_svg(raw)
        dest = OUT_DIR / f"{tid}_{k}.svg"
        dest.write_text(svg, encoding="utf-8")
        rows.append((tid, k, page, w0, h0, w, h, len(svg.encode("utf-8")), tex))

    # 生成 Rust 资源表
    lines = [
        "//! 核心公式 SVG 资源表（自动生成，请勿手改）。",
        "//! 生成脚本：`scripts/build_formula_svgs.py`（xelatex + dvisvgm，字形转 path）。",
        "",
        "pub fn formula_svg(tool_id: &str, idx: usize) -> Option<&'static [u8]> {",
        "    match (tool_id, idx) {",
    ]
    for tid, k, *_ in rows:
        lines.append(
            f'        ("{tid}", {k}) => Some(include_bytes!("../../assets/formulas/{tid}_{k}.svg")),'
        )
    lines += ["        _ => None,", "    }", "}", ""]
    RS_OUT.write_text("\n".join(lines), encoding="utf-8")

    total = sum(r[7] for r in rows)
    print(f"生成 SVG {len(rows)} 个，合计 {total/1024:.1f} KB")
    shrunk = [r for r in rows if r[3] > MAX_W + 0.01]
    if shrunk:
        print(f"超宽自动缩放 {len(shrunk)} 个：")
        for tid, k, page, w0, h0, w, h, n, _ in shrunk:
            print(f"  {tid}#{k}: {w0:.0f}x{h0:.0f} -> {w:.0f}x{h:.0f} (字体约 {13.75*MAX_W/w0:.1f}px)")
    print("最大宽度:", round(max(r[5] for r in rows), 1), "px; 最大高度:", round(max(r[6] for r in rows), 1), "px")
    print("资源表:", RS_OUT)


if __name__ == "__main__":
    main()