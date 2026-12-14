#!/usr/bin/env python3
"""qb_spatial_cli.py — 1-Command Zero-GPU 3D Manifold Linter & 4-View SSAO-Lite Blueprint CLI.

By 天青色 (QingBlue · @qingblue-ai · https://qing.blue) · SPDX-License-Identifier: Apache-2.0
"""

from __future__ import annotations

import argparse
import ctypes
import json
import platform
import shutil
import subprocess
from pathlib import Path


def ensure_compiled_cdylib(workdir: Path) -> Path:
    ext = ".dylib" if platform.system().lower() == "darwin" else ".so"
    so_path = workdir / f"libqb_spatial_core{ext}"
    rs_src = workdir / "qb_spatial_core.rs"
    if not so_path.is_file():
        rustc = shutil.which("rustc") or str(Path.home() / ".cargo" / "bin" / "rustc")
        if not Path(rustc).is_file() and not shutil.which(str(rustc)):
            raise RuntimeError("RUSTC_NOT_FOUND: install rustc to compile qb_spatial_core.rs")
        subprocess.run(
            [str(rustc), "--edition", "2021", "--crate-type", "cdylib", "-C", "opt-level=3", str(rs_src), "-o", str(so_path)],
            check=True,
        )
    return so_path


def run_demo_blueprint(workdir: Path, out_ppm: Path, size: int = 256) -> dict[str, object]:
    so_path = ensure_compiled_cdylib(workdir)
    lib = ctypes.CDLL(str(so_path))
    verts = (ctypes.c_float * 24)(
        0, 0, 0, 12, 0, 0, 12, 10, 0, 0, 10, 0,
        0, 0, 8, 12, 0, 8, 12, 10, 8, 0, 10, 8,
    )
    tris = (ctypes.c_uint32 * 36)(
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7,
        0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6,
        1, 2, 6, 1, 6, 5, 3, 0, 4, 3, 4, 7,
    )
    parts = (ctypes.c_uint32 * 12)(*([1] * 12))
    metrics = (ctypes.c_double * 8)()
    lib.qb_spatial_inspect_mesh.argtypes = [
        ctypes.POINTER(ctypes.c_float), ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_uint32), ctypes.POINTER(ctypes.c_uint32),
        ctypes.c_size_t, ctypes.POINTER(ctypes.c_double),
    ]
    lib.qb_spatial_inspect_mesh.restype = ctypes.c_int32
    lib.qb_spatial_render_quad_depth_ssao.argtypes = [
        ctypes.POINTER(ctypes.c_float), ctypes.c_size_t,
        ctypes.POINTER(ctypes.c_uint32), ctypes.POINTER(ctypes.c_uint32),
        ctypes.c_size_t, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_uint32,
        ctypes.POINTER(ctypes.c_uint8), ctypes.POINTER(ctypes.c_uint8),
    ]
    lib.qb_spatial_render_quad_depth_ssao.restype = ctypes.c_int32
    palette = (ctypes.c_uint8 * 16)(
        11, 19, 34, 255,
        148, 163, 184, 255,
        94, 234, 212, 255,
        15, 23, 42, 255,
    )
    rc_mesh = int(lib.qb_spatial_inspect_mesh(verts, 8, tris, parts, 12, metrics))
    rgba = (ctypes.c_uint8 * (size * size * 4))()
    rc_overflow = int(lib.qb_spatial_render_quad_depth_ssao(verts, 262145, tris, parts, 12, 1, size, size, palette, rgba))
    rc_render = int(lib.qb_spatial_render_quad_depth_ssao(verts, 8, tris, parts, 12, 1, size, size, palette, rgba))
    if rc_mesh != 0 or rc_overflow != -2 or rc_render != 0:
        raise RuntimeError(f"SPATIAL_KERNEL_CHECK_FAILED:mesh={rc_mesh},overflow={rc_overflow},render={rc_render}")
    rgb = bytearray(size * size * 3)
    for idx in range(size * size):
        rgb[idx * 3 : idx * 3 + 3] = bytes(rgba[idx * 4 : idx * 4 + 3])
    out_ppm.parent.mkdir(parents=True, exist_ok=True)
    out_ppm.write_bytes(f"P6\n{size} {size}\n255\n".encode("ascii") + bytes(rgb))
    return {
        "ok": True,
        "cdylib": str(so_path),
        "watertight": metrics[6] > 0.5,
        "volume": round(float(metrics[0]), 3),
        "surface_area": round(float(metrics[1]), 3),
        "ffi_overflow_guard_rc": rc_overflow,
        "blueprint_ppm": str(out_ppm),
        "blueprint_bytes": out_ppm.stat().st_size,
    }


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="qb-spatial-pipe 1-Command Zero-GPU Blueprint CLI")
    ap.add_argument("action", nargs="?", default="demo", choices=["demo", "build"])
    ap.add_argument("--dir", default=".")
    ap.add_argument("--out", default="./blueprint_4view.ppm")
    ap.add_argument("--size", type=int, default=256)
    args = ap.parse_args(argv)
    wdir = Path(args.dir).expanduser().resolve()
    if args.action == "build":
        so = ensure_compiled_cdylib(wdir)
        print(json.dumps({"ok": True, "cdylib": str(so)}, ensure_ascii=False, indent=2))
        return 0
    res = run_demo_blueprint(wdir, Path(args.out).expanduser().resolve(), size=args.size)
    print(json.dumps(res, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
