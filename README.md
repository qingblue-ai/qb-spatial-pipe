---
tasks:
- text-generation
license: Apache License 2.0
language:
- zh
- en
tags:
- spatial-ir
- rust
- gbnf
- cad
- geometry
- software-rasterizer
- ssao
- agent
---

# qb-spatial-pipe · 天青色空间语义微内核与零 GPU 四视图软光栅引擎

> **魔搭官方旗舰仓库**：本仓库隶属 **天青色 (QingBlue · [modelscope.cn/organization/qingblue-ai](https://www.modelscope.cn/organization/qingblue-ai))** 官方组织空间，提供零第三方依赖纯 Rust 几何流形核验、齐平接触容差碰撞审计、零 GPU 四视图无分支 SSAO-Lite 软光栅蓝图渲染及 33 行受限解码语法 `Spatial-IR v1.0`（官网：[https://qing.blue](https://qing.blue) · [English Documentation (`README_EN.md`)](./README_EN.md)）。

[**ModelScope 官方主仓 →**](https://modelscope.cn/models/qingblue-ai/qb-spatial-pipe) · [**GitHub 源码仓 →**](https://github.com/qingblue-ai/qb-spatial-pipe) · [**Hugging Face 镜像仓 →**](https://huggingface.co/qingblue/qb-spatial-pipe) · [**天青色官方门户专页 →**](https://qing.blue/models/qb-spatial-pipe/)

![QingBlue qb-spatial-pipe Architecture](./assets/spatial-ir-architecture.svg)

## 1. 为什么构建 `qb-spatial-pipe`？

大模型在生成参数化 3D 结构、机械装配或空间可视交互场时，长期面临三大系统瓶颈：

1. **自由代码语法幻觉与高词元税**：直接生成冗长 OpenSCAD / Three.js 脚本极易出现括号失配、非法布尔操作与非闭合破面；`spatial_ir.gbnf` 用 **33 行受限上下文无关语法**将空间生成收敛为确定性原语（`@skip_spatial` 秒退、`@spatial` 完整建模、`@spatial_tx` 增量事务补丁）。
2. **重型 CAD 依赖难以嵌入边缘/无头环境**：传统 C++ 几何内核体积数十 MB 且编译链复杂；`qb_spatial_core.rs` 仅使用 Rust 标准库（**0 外部 crate**，编译产物约 **328 KB** `cdylib`），任意 Linux / macOS 节点单条 `rustc` 命令即可在 1 秒内完成构建。
3. **无 WebGL / 无 GPU 容器的视觉盲区**：IM 卡片、服务端 CI 与无头沙盒无法启动浏览器 WebGL 上下文；内置的 **`qb_spatial_render_quad_depth_ssao`** 直接在纯 CPU `f64` 深度缓冲上一次性合成 **正视图 (Front)、右视图 (Right)、俯视图 (Top)、等轴测 (Isometric)** 四象限工程蓝图，自带无分支邻域环境光遮蔽（SSAO-Lite）、零件边界墨线与焦点部件高亮。

## 2. 仓库文件清单

| 文件路径 | 核心职责 |
| :--- | :--- |
| `qb_spatial_core.rs` | 零外部依赖纯 Rust 微内核（468 行），导出 3 个确定性 C-ABI 算子（流形体检、齐平容差碰撞检测、四视图 SSAO-Lite 软光栅） |
| `spatial_ir.gbnf` | `QingBlue Spatial-IR v1.0` 受限解码语法（33 行），兼容 `llama.cpp --grammar-file` 及主流结构化采样器 |
| `assets/spatial-ir-architecture.svg` | 天青色四阶空间语义编译与软光栅管线矢量架构图 |
| `README.md` / `README_ZH.md` | 中文旗舰技术文档与 FFI 快速上手指南 |
| `README_EN.md` | 英文旗舰技术文档（English Flagship System Card） |
| `LICENSE` / `NOTICE` / `CITATION.cff` | Apache-2.0 开源许可证、净室致谢声明与学术引用元数据 |

## 3. 一分钟极速上手（Rust `cdylib` 编译 + Python `ctypes` 调用）

### 3.1 单命令零依赖编译

```bash
# 从魔搭官方组织拉取仓库
pip install -U modelscope
modelscope download --model qingblue-ai/qb-spatial-pipe --local_dir ./qb-spatial-pipe
cd ./qb-spatial-pipe

# Linux 编译为 libqb_spatial_core.so（macOS 可将输出后缀改为 .dylib）
rustc --edition 2021 --crate-type cdylib -C opt-level=3 qb_spatial_core.rs -o libqb_spatial_core.so
ls -lh libqb_spatial_core.so
```

### 3.2 Python `ctypes` 零拷贝 FFI 实测示例

```python
import ctypes
from pathlib import Path

lib = ctypes.CDLL(str(Path("./libqb_spatial_core.so").resolve()))

# 1) 定义水密单位立方体网格（8 顶点，12 三角面，全部归属零件 part_id=1）
verts = (ctypes.c_float * 24)(
    0, 0, 0,  10, 0, 0,  10, 10, 0,  0, 10, 0,
    0, 0, 10, 10, 0, 10, 10, 10, 10, 0, 10, 10,
)
tris = (ctypes.c_uint32 * 36)(
    0, 2, 1,  0, 3, 2,  4, 5, 6,  4, 6, 7,
    0, 1, 5,  0, 5, 4,  2, 3, 7,  2, 7, 6,
    1, 2, 6,  1, 6, 5,  3, 0, 4,  3, 4, 7,
)
part_ids = (ctypes.c_uint32 * 12)(*([1] * 12))
metrics = (ctypes.c_double * 8)()

rc = lib.qb_spatial_inspect_mesh(verts, 8, tris, part_ids, 12, metrics)
assert rc == 0
print({
    "signed_volume": metrics[0],       # 1000.0
    "surface_area": metrics[1],        # 600.0
    "non_manifold_edges": metrics[2],  # 0.0 (严格水密流形)
    "boundary_edges": metrics[3],      # 0.0
    "degenerate_tris": metrics[4],     # 0.0
    "min_z": metrics[5],               # 0.0
    "max_z": metrics[6],               # 10.0
    "distinct_parts": metrics[7],      # 1.0
})

# 2) 齐平接触容差 AABB 体积碰撞审计（两个在 Z=10 齐平贴合的零件 -> 0 穿模冲突）
aabbs = (ctypes.c_double * 12)(
    0.0, 0.0, 0.0, 10.0, 10.0, 10.0,
    0.0, 0.0, 10.0, 10.0, 10.0, 20.0,
)
max_iou = ctypes.c_double()
colliding_pairs = ctypes.c_uint32()
rc_col = lib.qb_spatial_check_part_collisions(
    aabbs, ctypes.c_double(0.05), 2, ctypes.byref(max_iou), ctypes.byref(colliding_pairs)
)
assert rc_col == 0 and colliding_pairs.value == 0

# 3) 零 GPU 四视图 SSAO-Lite + 轮廓墨线 RGBA8 软光栅渲染（512x512）
# 调色板 16 字节: [bg(宋瓷深底), solid(天青主色), focal(高亮焦点), ink(描边墨线)]
palette = (ctypes.c_uint8 * 16)(
    11, 17, 32, 255,
    122, 176, 178, 255,
    56, 189, 248, 255,
    15, 23, 42, 255,
)
w, h = 512, 512
rgba = (ctypes.c_uint8 * (w * h * 4))()
rc_img = lib.qb_spatial_render_quad_depth_ssao(
    verts, 8, tris, part_ids, 12, 1, w, h, palette, rgba
)
assert rc_img == 0
print("Rendered 4-view RGBA8 buffer bytes:", len(rgba))
```

## 4. C-ABI 导出算子与返回码契约

| C-ABI 导出函数 | 输入上限与几何语义 | 输出指标 / 缓冲区 | 返回状态码 |
| :--- | :--- | :--- | :--- |
| `qb_spatial_inspect_mesh` | `num_verts <= 262,144`、`num_tris <= 524,288`；统计有向半边配对、三角面积与零件 `originalID` | `out_metrics[0..8]` (`f64`): `[体积, 表面积, 非流形边, 边界边, 退化面, min_z, max_z, 零件数]` | `0` 成功；`-1` 空指针；`-2` 越界或空网格；`-3` 含 `NaN/Inf`；`-4` 顶点索引越界 |
| `qb_spatial_check_part_collisions` | `num_parts <= 4,096`；扣除 `allow_touch_eps >= 0` 齐平容差后计算成对 3D AABB 交并比（`IoU > 1e-5` 计入穿模） | `*out_max_iou` (`f64`) 与 `*out_colliding_pairs` (`u32`) | `0` 成功；`-1` 空指针；`-2` `num_parts > 4096` 或容差非有限数 |
| `qb_spatial_render_quad_depth_ssao` | 画布宽高 `64..2048`；四象限正交/等轴测（偏航 `45 deg`、俯仰 `35.264 deg`）投影 + 4 邻域深度阶跃轮廓墨线 | `out_rgba` (`width * height * 4` 字节 `RGBA8`) | `0` 成功；`-1` 空指针；`-2` 分辨率越界或空网格 |

## 5. `Spatial-IR v1.0` 受限语法示例（`spatial_ir.gbnf`）

挂载 `llama.cpp` 受限语法解码（`llama-cli -m model.gguf --grammar-file spatial_ir.gbnf`）后，模型对于无需 3D 化的单点问答直接秒退 `@skip_spatial`；对空间结构问题则输出零语法错误的块级 IR 或增量事务 `@spatial_tx`：

```text
@spatial planetary_carrier unit=mm
defparam module=2.0 clearance=0.15 min=0.05 max=0.50 unit=mm
part base_plate cyl size=(80,80,8) at=(0,0,0) mat=celadon_primary tag=carrier
part sun_gear gear size=(32,32,14) at=(0,0,8) mat=focus_highlight teeth=16
contact sun_gear.bottom base_plate.top gap=0.15
section axis=z offset=12
orbit beat=1 yaw=45 pitch=35 zoom=1.15 focus=sun_gear
@end planetary_carrier
```

支持基于基准哈希的增量交互修改事务（`@spatial_tx`）：

```text
@spatial_tx planetary_carrier base=44e4652ceba6ae12
setparam clearance=0.20
extrude_part @tag:carrier delta=(0,0,2)
cut_part base_plate cyl size=(12,12,14) at=(0,0,0)
@end_tx
```

## 6. 净室开源许可与致谢（Apache-2.0）

本项目由 **天青色 (QingBlue · `qingblue-ai`)** 从零净室编写并以 **Apache-2.0** 协议开源（0 外部依赖，0 行第三方代码拷贝）。几何流形与接触容差校验契约致敬以下宽松协议开源项目（详见 [`NOTICE`](./NOTICE)）：

- `elalish/manifold`（Apache-2.0）：有向半边水密流形检验与 `originalID` 零件溯源语义；
- `KittyCAD/ezpz`（MIT）：齐平接触间隙容差与残差驱动碰撞校验理念；
- `arris-labs/arris`（MIT OR Apache-2.0）：跨平台确定性实体网格体检与无头视觉回归理念。

```bibtex
@software{qingblue2026qbspatialpipe,
  title   = {qb-spatial-pipe: Zero-Dependency Rust Spatial-IR v1.0 Mesh Verifier, Flush-Tolerant Collision Linter, and Zero-GPU 4-View SSAO-Lite Software Rasterizer},
  author  = {{QingBlue (TianQingSe) Open-Source AI Research Lab}},
  year    = {2026},
  version = {1.0.0},
  license = {Apache-2.0},
  url     = {https://github.com/qingblue-ai/qb-spatial-pipe}
}
```
