# ReservoirKit · 油藏工程计算器

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](https://www.rust-lang.org/)
[![Windows](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](#)

基于 **Rust + windui 0.40.0** 的 Windows 桌面计算软件，面向油藏工程 / 油气田开发中的常用计算与学习场景：**44 个即开即算的计算工具、49 个例题与习题范例、93 条 LaTeX 排版公式**，单文件 exe、无运行时依赖，默认内存约 8 MB。

## 功能亮点

| 能力 | 实现 |
| --- | --- |
| 计算工具 | 44 个，覆盖油气藏地质储量、流体物性、岩石物性、压力与温度、气藏/油藏物质平衡、油井与气井试井、产量递减、水驱油藏、底水油藏、开发指标与技术经济、一元线性回归 |
| 算例预设 | 49 个，每个工具内置对应计算范例，一键填入参数并自动计算 |
| 公式呈现 | 核心公式用标准 LaTeX 排版，经 xelatex + dvisvgm 转为透明底矢量 SVG 并内嵌进 exe；随界面缩放按 DPI 矢量光栅化，分式、根号、上下标、求和号清晰规范 |
| 实时计算 | 输入框回车即算，“计算 / 重置”按钮，输入逐工具缓存，切页不丢 |
| 界面缩放 | 90% / 100% / 110% / 125% / 150% / 175% / 200%；默认“自动”按屏幕 DPI 自适应（高分屏封顶 125%） |
| 低内存 | 默认自动 125% 下 Private Bytes 约 8.0–8.5 MB；状态栏实时显示内存用量（每秒刷新一次） |
| 刷新帧率 | 状态栏呼吸灯按 32 ms 节拍局部重绘，稳定约 30 FPS；内存与帧率文字每秒才更新一次，避免数字跳动晃眼 |
| 单实例 | 命名互斥量 + windui 单实例仲裁；重复启动会唤起已有窗口并退出，不会多开 |
| 软件图标 | exe 资源图标与窗口/任务栏图标均已嵌入；无边框自绘标题栏 |
| 开源协议 | MIT License（`vendor/windui` 保留其原有 MIT / Apache-2.0 许可） |

## 界面预览

**主界面（自动 125%）**

![主界面](screenshots/01-main-125.png)

**水压驱动物质平衡（LaTeX 公式卡）**

![水压驱动物质平衡](screenshots/03-water-drive-formulas.png)

**200% 缩放**

![200% 缩放](screenshots/02-zoom-200.png)

**Horner 压降/压力恢复试井公式**

![Horner 试井公式](screenshots/04-horner-formula.png)

**Buckley-Leverett 分流率与 Welge 切线法前缘**

![Welge 前缘](screenshots/05-welge-formula.png)

## 快速开始

### 环境要求

- Windows 10 / 11 x64
- Rust stable（MSVC toolchain）

### 从源码构建

```powershell
cargo test --release
cargo build --release
# 产物：target\release\ReservoirKit.exe
```

验证自检（44 个工具默认参数 + 49 个范例）：

```powershell
target\release\ReservoirKit.exe --selftest
```

> release 版为 Windows GUI 子系统，`--selftest` / `--list` 的 stdout 在普通终端不显示，可用退出码判断（`--selftest` 成功时退出码 0）。

### 重新生成公式 SVG（可选）

仓库已包含生成的 `assets/formulas/*.svg` 与内嵌资源表；只有修改 `src/tools/chXX.rs` 里的 LaTeX 公式源码时才需要重跑：

```powershell
python -X utf8 scripts\build_formula_svgs.py
```

需要 `xelatex`、`dvisvgm`（TeX Live）和 Microsoft YaHei 字体。脚本解析 `src/tools/chXX.rs` 的 `formulas` 字段，生成多页 LaTeX，经 `xelatex -no-pdf` 与 `dvisvgm --no-fonts` 输出字形转路径的 SVG，并重写 `src/tools/formula_assets.rs`。

## 快捷键

| 操作 | 说明 |
| --- | --- |
| `Ctrl` + `=` / `Ctrl` + `-` | 逐档放大 / 缩小界面（最高 200%） |
| `Ctrl` + `0` | 恢复自动缩放（按屏幕 DPI 自适应） |
| `↑` / `↓` | 上一个 / 下一个工具 |
| `F1` | 关于 / 使用说明 |
| `Esc` | 关闭对话框（不退出程序） |

命令行（调试 / 验收用，不参与单实例仲裁）：

```text
ReservoirKit.exe                                             正常启动（单实例）
ReservoirKit.exe --screenshot out.png [--size W H] [--scale f]   离屏截图
ReservoirKit.exe --selftest                                  计算全部工具默认参数与范例
ReservoirKit.exe --list                                      列出全部工具、字段与范例
```

## 工具清单（44 个）

| 章节 | 工具数 | 范例数 | 工具（id · 标题） |
| --- | ---: | ---: | --- |
| 第1章 油气藏概述 | 3 | 3 | `oil-reserves` 油藏地质储量（容积法）；`gas-reserves` 气藏地质储量（容积法）；`mobility-pi` 流度与采油（产能）指数 |
| 第2章 油气藏流体 | 2 | 4 | `gas-pvt` 天然气偏差因子与物性；`oil-pvt` 原油体积系数、收缩率与密度 |
| 第3章 油气藏岩石 | 6 | 7 | `porosity-stats` 孔隙度统计与平均；`perm-stats` 渗透率非均质性统计；`rock-compress` 岩石压缩系数（弹性模量法）；`capillary` 毛管压力与孔喉（Laplace）；`relperm-end` 相渗端点与驱油效率；`stress-sens` 应力敏感指数 SIp |
| 第4章 压力与温度 | 3 | 3 | `pressure-state` 压力系数与压力状态判别；`geothermal` 温深方程与地温梯度；`overburden` 上覆压力·骨架应力·流体压力 |
| 第5章 气藏物质平衡 | 3 | 3 | `gas-indicator` p/Z 指示曲线求地质储量；`gas-predict` 定容气藏物质平衡预测与采收率；`gas-apparent` 水驱气藏视地质储量 Ga |
| 第6章 油藏物质平衡 | 5 | 7 | `elastic-indicator` 弹性驱动指示曲线求动态地质储量；`elastic-recovery` 弹性采收率（压降至泡点）；`water-drive-balance` 水压驱动物质平衡、驱动指数与注采比；`general-material-balance` 综合驱动物质平衡通式；`fetkovich-influx` Fetkovich 离散水侵量计算 |
| 第7章 油井试井 | 4 | 4 | `well-damage` 表皮因子与完善程度评价；`ipr-stabilized` 稳定试井指示曲线与无阻流量；`horner-buildup` Horner 压力恢复试井解释；`diffusivity-radius` 导压系数与探测半径 |
| 第8章 气井试井 | 1 | 1 | `gas-deliverability` 气井二项式 / 指数式产能方程与无阻流量 |
| 第9章 产量递减 | 6 | 6 | `decline-fit` 递减诊断与指数 / 直线拟合；`decline-fit-linear` 直线递减诊断与参数拟合；`exp-forecast` 指数递减预测与可采储量；`linear-forecast` 直线递减预测与可采储量；`unified-decline` Arps 统一递减方程预测；`weng-model` 翁氏模型（全程产量曲线） |
| 第10章 水驱油藏 | 2 | 2 | `bl-welge` Buckley-Leverett 分流率与 Welge 切线法前缘；`type-a-waterflood` 甲型水驱曲线分析与含水预测 |
| 第11章 底水油藏 | 3 | 3 | `dupuit-critical` 底水油井 Dupuit 临界产量；`baffle-critical` 不渗透隔板临界产量与增产倍数；`baffle-breakthrough` 带隔板底水油井见水时间（简化式） |
| 第12章 开发指标与技术经济 | 6 | 6 | `well-spacing` 井网密度与井距；`optimum-density` 最佳井网密度与经济极限井网；`rate-life` 采油速度、稳产期与开采年限；`two-stage-forecast` 两段式开发指标预测（稳产 + 指数递减）；`decline-rates` 自然递减率与综合递减率；`appendix-regression` 一元线性回归与相关系数 |

> 部分方法无现成编号算例，界面内使用自设演示数据并明确标注，不与教材原题混淆。

## 项目结构

```text
ReservoirKit/
├─ Cargo.toml / Cargo.lock / build.rs / app.manifest / .gitignore
├─ LICENSE                          MIT 许可证
├─ README.md
├─ assets/
│  ├─ app.ico / app-icon-*.png      程序图标
│  └─ formulas/*.svg                93 个 LaTeX 公式 SVG（内嵌进 exe）
├─ scripts/
│  └─ build_formula_svgs.py         LaTeX → SVG → 资源表生成脚本
├─ screenshots/                     软件运行截图
├─ src/
│  ├─ main.rs                        入口：单实例、启动、窗口装配、命令行模式
│  ├─ sys.rs                         Private Bytes 采样、单实例互斥量
│  ├─ icon.rs / theme.rs             图标与配色主题
│  ├─ model.rs                       Settings、Signal 状态、缩放逻辑、计算调度
│  ├─ ui.rs                          标题栏、侧栏、工具页、公式卡、状态栏
│  ├─ calc/ch01..ch12.rs             12 章公式层（纯函数 + 单元测试）
│  └─ tools/
│     ├─ ch01..ch12.rs               44 个工具规格、LaTeX 公式源码、字段与范例
│     ├─ formula_assets.rs           自动生成的公式 SVG 内嵌资源表
│     └─ mod.rs                      注册表 + 回归门禁
└─ vendor/windui/                   windui 0.40.0 本地源码（保留上游 MIT / Apache-2.0 许可）
```

## 技术实现

- **界面框架**：`windui 0.40.0`（vendored，`default-features = false, features = ["i18n", "svg"]`），软件光栅单缓冲；自定义无边框标题栏、深色章节侧栏与浅色内容区，青绿 `#0E7490` + 金色 `#B45309` 配色。
- **LaTeX 公式**：`ToolSpec.formulas` 存标准 LaTeX 源码；生成期用 xelatex（`preview` 多页 tightpage）排版、dvisvgm（`--no-fonts --exact`）导出透明底 SVG，字形全部转为路径，运行时无需安装 TeX 或额外字体；公式颜色 `#123B52`，超宽公式等比缩到 440 逻辑 px，过长公式用 `aligned` 多行排版。
- **低内存与单实例**：复用已验证的 windui 单缓冲补丁；启动不聚焦输入框以避开中文输入法 TSF 常驻开销；命名互斥量 + 单实例唤起。
- **状态栏**：自绘 Widget，以 32 ms 节拍调用 `request_repaint_in_after` 只重绘状态栏区域（约 30 FPS）；内存与 FPS 文字按 1 秒窗口刷新一次。
- **图标**：`build.rs` 调用 Windows SDK `rc.exe` 将 `assets/app.ico` 编译并链入 exe，同时嵌入 `app.manifest`（PerMonitorV2 DPI 感知）。

## 验证与实测

- 单元测试与回归门禁：`cargo test --release` → **47 passed, 0 failed**（覆盖 12 章公式、44 工具默认参数、49 范例数与 93 条公式资源完整性）。
- 自检：`ReservoirKit.exe --selftest` → 退出码 0，`ok=49, fail=0`。
- 内存实测（Windows 11，2560×1600，系统 DPI 175%）：自动 125% 下 Private Bytes **8.04–8.27 MB**；200% 缩放约 **16.2 MB**（帧缓冲按物理像素面积增长）。
- 帧率实测：自动 125% 下状态栏显示 **30.2 FPS**，200% 下 29.0 FPS；文字每秒刷新一次。

## 开发说明

- **Harness 框架**：本项目在豆包办公模式（Doubao Work）的 Agent Harness 中开发完成。由单一主 Agent 驱动本地工具调用循环，使用文件读写、PowerShell 命令执行、Cargo 构建与单元测试、界面截图验证与资源嵌入检查等能力；构建和测试均在本地 Windows 环境执行。
- **使用模型**：DeepSeek V4.1 FLASH 1214，用于代码生成、问题分析与文档编写。

## 出处与特别鸣谢

本项目的知识体系、章节结构与公式方法参考了 **李传亮老师《油藏工程原理》（第三版，石油工业出版社）**。

**特别鸣谢李传亮老师！** 感谢李老师编写出这本逻辑严谨、内容扎实、极具工程价值的优秀教材，为油藏工程知识的学习、梳理以及本次软件开发提供了重要的理论框架和知识依据。

## 版权与免责声明

- 本项目是独立实现的油藏工程计算工具，仓库中**不包含**教材 PDF、扫描件、教材配套解释文档、习题原文或任何教材提取文件。
- 界面与文档中出现的书名、章节名、例题 / 习题编号仅用于说明知识体系来源与对照学习；相关著作权归李传亮老师及出版社所有，本项目与作者及出版社无隶属或授权关系。
- **本项目中的公式、方法、算例与界面文字由 AI 辅助整理，尚未经过作者逐项人工检验，可能存在疏漏或错误**；使用前请结合教材、行业规范或专业工程师判断复核。
- 项目中的数学公式、常量与油藏工程方法属于公有领域科学方法与通用工程知识；代码以 MIT 协议开源。
- 计算结果仅供学习、科研与工程估算参考，不构成正式开发方案或储量评估结论。

## 反馈与勘误

如发现公式推导、计算算例、界面文字或文档描述有问题，欢迎提出反馈：

1. 提交 Issue，说明问题所在与依据；
2. Fork 后从 `main` 切出分支完成修改，推送分支并提交 Pull Request；
3. 也欢迎直接推送修正分支供核对。

## 作者

- HCLEMINI
- 豆包（Doubao）
- DeepSeek

## 许可

本项目使用 [MIT License](LICENSE)。`vendor/windui` 保留其原有 MIT / Apache-2.0 许可与版权声明。