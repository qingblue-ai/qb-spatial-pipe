---
tasks:
- text-generation
license: Apache License 2.0
language: [en, zh]
tags: [spatial-ir, rust, gbnf, cad, software-rasterizer, ssao, agent, qingblue]
---

# qb-spatial-pipe (v1.3.0 · QingBlue Spatial-IR v1.0 Microkernel) & Zero-GPU 4-View SSAO Rasterizer

> **Official Release by QingBlue ([`qingblue-ai`](https://www.modelscope.cn/organization/qingblue-ai))**: Zero-dependency pure-Rust (`<350 KB` compiled `cdylib`) watertight manifold mesh verifier, flush-tolerant volumetric collision linter, zero-GPU 4-view branchless SSAO-lite software rasterizer, and 33-line constrained decoding grammar (`Spatial-IR v1.0`). ([Chinese Edition `README_ZH.md`](./README_ZH.md) · [Official Portal](https://qing.blue/models/qb-spatial-pipe/))

[**ModelScope Official Repo →**](https://modelscope.cn/models/qingblue-ai/qb-spatial-pipe) · [**GitHub Repository →**](https://github.com/qingblue-ai/qb-spatial-pipe) · [**Hugging Face Mirror →**](https://huggingface.co/qingblue-ai/qb-spatial-pipe) · [**QingBlue Lab Portal →**](https://qing.blue/models/qb-spatial-pipe/)

![QingBlue qb-spatial-pipe Architecture](./assets/spatial-ir-architecture.svg)

## 1. Overview & First-Principles Motivation

When LLMs and multimodal agents synthesize parametric 3D assemblies, architectural layouts, or interactive spatial stages, unconstrained code generation suffers from syntax hallucinations, heavy CAD runtime dependencies, and WebGL unavailability in headless or mobile chat environments.

**`qb-spatial-pipe`** solves all three bottlenecks in a tiny, auditable Apache-2.0 clean-room package:

- **33-Line Constrained Spatial Grammar (`spatial_ir.gbnf`)**: Guarantees zero syntax errors during LLM decoding via `llama.cpp` GBNF grammars, supporting instant non-spatial short-circuiting (`@skip_spatial`), full parametric blocks (`@spatial ... @end`), and hash-anchored incremental edit transactions (`@spatial_tx ... @end_tx`).
- **Zero-Dependency Rust C-ABI Microkernel (`qb_spatial_core.rs`)**: Uses Rust `std` exclusively (`0` external crates), compiling in under a second to a `<350 KB` shared library (`libqb_spatial_core.so` / `.dylib`) callable via zero-copy `ctypes` or C/C++/Rust FFI.
- **Zero-GPU 4-View Blueprint Rasterizer (`qb_spatial_render_quad_depth_ssao`)**: Renders **Front, Right, Top, and Isometric** (`yaw = 45 deg`, `pitch = 35.264 deg`) orthographic quadrants onto an `RGBA8` buffer using a pure-CPU `f64` Z-buffer, branchless 4-neighbor SSAO-lite shading, part-boundary & depth-jump ink silhouettes, and focal-part highlighting.

## 2. Repository Contents

| Path | Description |
| :--- | :--- |
| `qb_spatial_core.rs` | 468-line zero-dependency Rust microkernel exporting 3 deterministic `extern "C"` verification and rendering kernels |
| `spatial_ir.gbnf` | 33-line `QingBlue Spatial-IR v1.0` grammar for constrained LLM decoding (`llama.cpp --grammar-file`) |
| `assets/spatial-ir-architecture.svg` | Vector pipeline diagram of the 4-stage Spatial-IR verification and software rasterization flow |
| `README.md` / `README_ZH.md` | Chinese flagship system card and FFI quick-start guide |
| `README_EN.md` | English flagship system card and C-ABI specification |
| `LICENSE` / `NOTICE` / `CITATION.cff` | Apache-2.0 license, clean-room conceptual attributions, and Citation File Format 1.2.0 metadata |

## 3. 1-Minute Quick Start (Rust `cdylib` + Python `ctypes` FFI)

### 3.1 Build Shared Library with Zero External Crates

```bash
git clone https://github.com/qingblue-ai/qb-spatial-pipe.git
cd qb-spatial-pipe

# Compile on Linux (.so) or macOS (.dylib) using stock rustc
rustc --edition 2021 --crate-type cdylib -C opt-level=3 qb_spatial_core.rs -o libqb_spatial_core.so
```

### 3.2 Run Mesh Inspection, Flush Collision Audit & 4-View SSAO Render from Python

```python
import ctypes
from pathlib import Path

lib = ctypes.CDLL(str(Path("./libqb_spatial_core.so").resolve()))

# Watertight 10x10x10 mm box (8 vertices, 12 triangles, part_id=1)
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

assert lib.qb_spatial_inspect_mesh(verts, 8, tris, part_ids, 12, metrics) == 0
assert metrics[0] == 1000.0 and metrics[1] == 600.0 and metrics[2] == 0.0  # watertight!

# Flush-contact collision audit (two boxes touching at Z=10 with 0.05 mm flush tolerance)
aabbs = (ctypes.c_double * 12)(0, 0, 0, 10, 10, 10,  0, 0, 10, 10, 10, 20)
max_iou = ctypes.c_double()
pairs = ctypes.c_uint32()
assert lib.qb_spatial_check_part_collisions(
    aabbs, ctypes.c_double(0.05), 2, ctypes.byref(max_iou), ctypes.byref(pairs)
) == 0
assert pairs.value == 0

# Render 512x512 4-view blueprint (4 RGBA slots: bg, solid, focal, ink)
palette = (ctypes.c_uint8 * 16)(
    11, 17, 32, 255,   122, 176, 178, 255,
    56, 189, 248, 255, 15, 23, 42, 255,
)
rgba = (ctypes.c_uint8 * (512 * 512 * 4))()
assert lib.qb_spatial_render_quad_depth_ssao(
    verts, 8, tris, part_ids, 12, 1, 512, 512, palette, rgba
) == 0
```

## 4. C-ABI Specification & Error Codes

| Exported C-ABI Function | Bounds & Invariants | Output Layout | Return Codes |
| :--- | :--- | :--- | :--- |
| `qb_spatial_inspect_mesh` | `num_verts <= 262,144`, `num_tris <= 524,288`; directed half-edge `(fwd, rev)` parity & `originalID` part tracking | `out_metrics[8]` (`f64`): `[signed_volume, surface_area, non_manifold_edges, boundary_edges, degenerate_tris, min_z, max_z, distinct_parts]` | `0` OK; `-1` null ptr; `-2` empty/overflow bounds; `-3` non-finite vertex; `-4` triangle index OOB |
| `qb_spatial_check_part_collisions` | `num_parts <= 4,096`; subtracts `allow_touch_eps >= 0.0` per axis before computing 3D AABB `IoU > 1e-5` | `*out_max_iou` (`f64`), `*out_colliding_pairs` (`u32`) | `0` OK; `-1` null ptr; `-2` `num_parts > 4096` or non-finite tolerance |
| `qb_spatial_render_quad_depth_ssao` | `64 <= width, height <= 2,048`; 4-quadrant Z-buffer + 4-neighbor SSAO-lite & silhouette pass (`sil_thresh = 0.045 * diag`) | `out_rgba` (`width * height * 4` bytes `RGBA8`) | `0` OK; `-1` null ptr; `-2` invalid dimensions or empty mesh |

## 5. `Spatial-IR v1.0` Grammar Walkthrough (`spatial_ir.gbnf`)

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

## 6. Clean-Room License & Attribution

Authored from scratch by **QingBlue (`qingblue-ai`)** under **Apache-2.0** with zero external dependencies. Conceptual manifold and contact invariants credit `elalish/manifold` (Apache-2.0), `KittyCAD/ezpz` (MIT), and `arris-labs/arris` (MIT OR Apache-2.0); see [`NOTICE`](./NOTICE) and [`CITATION.cff`](./CITATION.cff).

## Six-Section Engineering Monographs

- [**Bundled Spatial-IR & Clean-Room Monograph (`docs/en/INDEX.md`) ->**](./docs/en/INDEX.md) · [**Chinese Monograph (`docs/zh/INDEX.md`) ->**](./docs/zh/INDEX.md) · [**Full 1+14 Web Monograph Suite ->**](https://qing.blue/blog/monographs/)
