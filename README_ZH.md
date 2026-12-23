---
tasks:
- text-generation
license: Apache License 2.0
language: [zh, en]
tags: [spatial-ir, rust, gbnf, cad, software-rasterizer, ssao, agent]
---

# qb-spatial-pipe (v1.3.0 · 内置一键出图 CLI 旗舰版)
### 零外部依赖纯 Rust 三维流形微内核 · 33 行 `Spatial-IR` 受限解码语法 · 零 GPU 四视图 `SSAO-Lite` 工程蓝图软光栅引擎

**出品：QingBlue ([@qingblue-ai](https://github.com/qingblue-ai) · [https://qing.blue](https://qing.blue))** · **Apache-2.0**

[**ModelScope 官方仓 →**](https://modelscope.cn/models/qingblue-ai/qb-spatial-pipe) · [**GitHub 源码仓 →**](https://github.com/qingblue-ai/qb-spatial-pipe) · [**Hugging Face 仓 →**](https://huggingface.co/qingblue-ai/qb-spatial-pipe) · [**512K 旗舰大模型 `Qwen4-35B-A3B-ZeroSpine-512K` →**](https://modelscope.cn/models/qingblue-ai/Qwen4-35B-A3B-ZeroSpine-512K) · [**空间微内核六段式单行本 (`docs/zh/INDEX.md`) →**](./docs/zh/INDEX.md) · [**1+14 官网技术专栏 →**](https://qing.blue/blog/monographs/) · [**English (`README_EN.md`) →**](./README_EN.md)

![QingBlue qb-spatial-pipe Architecture](./assets/spatial-ir-architecture.svg)

## 一、 横向方案实力对比（为什么大模型空间建模需要 `qb-spatial-pipe`？）

| 对比维度 | **`qb-spatial-pipe`（QingBlue v1.3.0）** | 自由生成 OpenSCAD / Three.js | 传统重型 C++ CAD 内核 (OCCT 等) | 浏览器无头 WebGL 截图 |
| :--- | :---: | :---: | :---: | :---: |
| **第三方依赖与构建耗时** | **`0` 外部 crate，单文件 `rustc` 1 秒编完** | 需 Node/浏览器或重型 GUI | 数十 MB 依赖链、编译数十分钟 | 需 Chromium + GPU 驱动 |
| **语法合法性与破面控制** | **33 行 `spatial_ir.gbnf` 受限解码 + 有向半边水密体检** | 括号失配与非流形破面频发 | 无大模型受限采样语法层 | 无几何拓扑校验 |
| **无 GPU 容器蓝图渲染** | **纯 CPU `f64` 四视图（正/右/俯/等轴测）无分支 `SSAO-Lite`** | 无法在纯服务端直接出图 | 需外接渲染管线 | 无 GPU 容器直接崩溃 |
| **C-ABI 内存边界安全** | **硬锁 `num_verts <= 262,144` / `num_tris <= 524,288` 越界秒拒(`-2`)** | 脚本运行时异常 | 裸指针易触发段错误 | 显存溢出崩溃 |
| **开箱体验** | **`python3 qb_spatial_cli.py demo` 一键自动编译并生成四视图蓝图** | 多步手工配置 | 复杂 CMake 工程 | 需配置 Xvfb/EGL |

## 二、 10 秒一键开箱（自动编译 Rust 动态库 + 流形体检 + 生成四视图工程蓝图）

```bash
git clone https://github.com/qingblue-ai/qb-spatial-pipe.git
cd qb-spatial-pipe

# 自动调用 rustc 编译动态库、验证 C-ABI 越界防护并输出 4 视图 SSAO-Lite 工程蓝图 blueprint_4view.ppm
python3 qb_spatial_cli.py demo --out ./blueprint_4view.ppm
```
