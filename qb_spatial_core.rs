// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 QingBlue (天青色 / qingblue-ai) & Xiaojun OS.
//
// qb_spatial_core.rs — Zero-dependency pure-Rust (<1 MB) geometric verification,
// volumetric collision linter, and zero-GPU 4-view branchless SSAO-lite + silhouette
// software rasterizer for QingBlue Spatial-IR v1.0.
//
// Clean-room authored under Apache-2.0 referencing permissive contracts:
// - elalish/manifold (Apache-2.0): watertight half-edge manifoldness & originalID tracking
// - KittyCAD/ezpz (MIT): residual-driven contact & clearance verification
// - arris-labs/arris (MIT OR Apache-2.0): deterministic cross-platform solid inspection
// Clean-room authored from scratch under Apache-2.0 with zero external dependencies.

use std::collections::HashMap;
use std::slice;

#[inline]
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn norm3(a: [f64; 3]) -> [f64; 3] {
    let len = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    if len > 1e-12 {
        [a[0] / len, a[1] / len, a[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// Inspect a triangle mesh with per-triangle `originalID` part provenance.
/// Writes 8 `f64` metrics into `out_metrics`:
/// `[signed_volume, surface_area, non_manifold_edges, boundary_edges, degenerate_tris, min_z, max_z, distinct_parts]`
#[no_mangle]
pub unsafe extern "C" fn qb_spatial_inspect_mesh(
    verts: *const f32,
    num_verts: usize,
    tris: *const u32,
    part_ids: *const u32,
    num_tris: usize,
    out_metrics: *mut f64,
) -> i32 {
    if verts.is_null() || tris.is_null() || part_ids.is_null() || out_metrics.is_null() {
        return -1;
    }
    if num_verts == 0 || num_tris == 0 || num_verts > 262_144 || num_tris > 524_288 {
        return -2;
    }
    let v_slice = slice::from_raw_parts(verts, num_verts * 3);
    let t_slice = slice::from_raw_parts(tris, num_tris * 3);
    let p_slice = slice::from_raw_parts(part_ids, num_tris);
    let out = slice::from_raw_parts_mut(out_metrics, 8);

    for val in v_slice.iter() {
        if !val.is_finite() {
            return -3;
        }
    }

    let mut min_z = f64::INFINITY;
    let mut max_z = f64::NEG_INFINITY;
    for vi in 0..num_verts {
        let z = v_slice[vi * 3 + 2] as f64;
        if z < min_z {
            min_z = z;
        }
        if z > max_z {
            max_z = z;
        }
    }

    let mut signed_vol6 = 0.0_f64;
    let mut area_sum = 0.0_f64;
    let mut degen_count = 0usize;
    let mut edge_counts: HashMap<(u32, u32), (u32, u32)> = HashMap::with_capacity(num_tris * 2);
    let mut parts_seen: HashMap<u32, u32> = HashMap::new();

    for ti in 0..num_tris {
        let i0 = t_slice[ti * 3] as usize;
        let i1 = t_slice[ti * 3 + 1] as usize;
        let i2 = t_slice[ti * 3 + 2] as usize;
        if i0 >= num_verts || i1 >= num_verts || i2 >= num_verts {
            return -4;
        }
        *parts_seen.entry(p_slice[ti]).or_insert(0) += 1;

        let p0 = [
            v_slice[i0 * 3] as f64,
            v_slice[i0 * 3 + 1] as f64,
            v_slice[i0 * 3 + 2] as f64,
        ];
        let p1 = [
            v_slice[i1 * 3] as f64,
            v_slice[i1 * 3 + 1] as f64,
            v_slice[i1 * 3 + 2] as f64,
        ];
        let p2 = [
            v_slice[i2 * 3] as f64,
            v_slice[i2 * 3 + 1] as f64,
            v_slice[i2 * 3 + 2] as f64,
        ];

        signed_vol6 += dot3(cross3(p0, p1), p2);
        let cr = cross3(sub3(p1, p0), sub3(p2, p0));
        let dbl_area = (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        if dbl_area <= 1e-11 || i0 == i1 || i1 == i2 || i2 == i0 {
            degen_count += 1;
        } else {
            area_sum += 0.5 * dbl_area;
        }

        let edges = [
            (i0 as u32, i1 as u32),
            (i1 as u32, i2 as u32),
            (i2 as u32, i0 as u32),
        ];
        for (u, v) in edges {
            if u == v {
                continue;
            }
            if u < v {
                let entry = edge_counts.entry((u, v)).or_insert((0, 0));
                entry.0 += 1;
            } else {
                let entry = edge_counts.entry((v, u)).or_insert((0, 0));
                entry.1 += 1;
            }
        }
    }

    let mut non_manifold = 0usize;
    let mut boundary = 0usize;
    for (_edge, (fwd, rev)) in edge_counts.iter() {
        let tot = *fwd + *rev;
        if tot == 1 {
            boundary += 1;
            non_manifold += 1;
        } else if *fwd != *rev {
            non_manifold += 1;
        }
    }

    out[0] = (signed_vol6 / 6.0).abs();
    out[1] = area_sum;
    out[2] = non_manifold as f64;
    out[3] = boundary as f64;
    out[4] = degen_count as f64;
    out[5] = min_z;
    out[6] = max_z;
    out[7] = parts_seen.len() as f64;
    0
}

/// Pairwise AABB volumetric IoU collision check across distinct parts (`allow_touch_eps` flush tolerance).
#[no_mangle]
pub unsafe extern "C" fn qb_spatial_check_part_collisions(
    aabbs: *const f64,
    allow_touch_eps: f64,
    num_parts: usize,
    out_max_iou: *mut f64,
    out_colliding_pairs: *mut u32,
) -> i32 {
    if aabbs.is_null() || out_max_iou.is_null() || out_colliding_pairs.is_null() {
        return -1;
    }
    if num_parts > 4096 || !allow_touch_eps.is_finite() {
        return -2;
    }
    if num_parts <= 1 {
        *out_max_iou = 0.0;
        *out_colliding_pairs = 0;
        return 0;
    }
    let boxes = slice::from_raw_parts(aabbs, num_parts * 6);
    let eps = allow_touch_eps.max(0.0);
    let mut max_iou = 0.0_f64;
    let mut collisions = 0u32;

    for i in 0..num_parts {
        let a = &boxes[i * 6..i * 6 + 6];
        let vol_a = ((a[3] - a[0]).max(0.0)) * ((a[4] - a[1]).max(0.0)) * ((a[5] - a[2]).max(0.0));
        for j in (i + 1)..num_parts {
            let b = &boxes[j * 6..j * 6 + 6];
            let ox = (a[3].min(b[3]) - a[0].max(b[0]) - eps).max(0.0);
            let oy = (a[4].min(b[4]) - a[1].max(b[1]) - eps).max(0.0);
            let oz = (a[5].min(b[5]) - a[2].max(b[2]) - eps).max(0.0);
            let inter = ox * oy * oz;
            if inter > 1e-9 {
                let vol_b =
                    ((b[3] - b[0]).max(0.0)) * ((b[4] - b[1]).max(0.0)) * ((b[5] - b[2]).max(0.0));
                let union = (vol_a + vol_b - inter).max(1e-9);
                let iou = inter / union;
                if iou > 1e-5 {
                    collisions += 1;
                    if iou > max_iou {
                        max_iou = iou;
                    }
                }
            }
        }
    }
    *out_max_iou = max_iou;
    *out_colliding_pairs = collisions;
    0
}

#[inline]
fn project_view(p: [f64; 3], center: [f64; 3], scale: f64, quadrant: usize) -> (f64, f64, f64) {
    let q = sub3(p, center);
    match quadrant {
        0 => (q[0] * scale, -q[2] * scale, q[1]), // Front (X, -Z), depth Y
        1 => (q[1] * scale, -q[2] * scale, -q[0]), // Right (Y, -Z), depth -X
        2 => (q[0] * scale, -q[1] * scale, -q[2]), // Top (X, -Y), depth -Z
        _ => {
            // Isometric (yaw 45 deg, pitch ~35.264 deg)
            let c45 = std::f64::consts::FRAC_1_SQRT_2;
            let rx = (q[0] - q[1]) * c45;
            let ry_tmp = (q[0] + q[1]) * c45;
            let sp = 0.577_350_269_189_625_8;
            let cp = 0.816_496_580_927_726;
            let sy = ry_tmp * sp - q[2] * cp;
            let depth = ry_tmp * cp + q[2] * sp;
            (rx * scale, sy * scale, depth)
        }
    }
}

/// Zero-GPU 4-view (`front`, `right`, `top`, `iso`) Z-buffer software rasterizer
/// with branchless SSAO-lite neighborhood occlusion and depth-discontinuity silhouettes.
/// `palette_rgba` supplies 4 semantic RGBA colors (16 bytes): `[bg, solid, focal, ink]`.
#[no_mangle]
pub unsafe extern "C" fn qb_spatial_render_quad_depth_ssao(
    verts: *const f32,
    num_verts: usize,
    tris: *const u32,
    part_ids: *const u32,
    num_tris: usize,
    focal_part_id: u32,
    width: u32,
    height: u32,
    palette_rgba: *const u8,
    out_rgba: *mut u8,
) -> i32 {
    if verts.is_null()
        || tris.is_null()
        || part_ids.is_null()
        || palette_rgba.is_null()
        || out_rgba.is_null()
    {
        return -1;
    }
    let w = width as usize;
    let h = height as usize;
    if w < 64 || h < 64 || w > 2048 || h > 2048 || num_verts == 0 || num_tris == 0 || num_verts > 262_144 || num_tris > 524_288 {
        return -2;
    }
    let v_slice = slice::from_raw_parts(verts, num_verts * 3);
    let t_slice = slice::from_raw_parts(tris, num_tris * 3);
    let p_slice = slice::from_raw_parts(part_ids, num_tris);
    let pal = slice::from_raw_parts(palette_rgba, 16);
    let img = slice::from_raw_parts_mut(out_rgba, w * h * 4);

    let bg = [pal[0], pal[1], pal[2], pal[3]];
    let solid = [pal[4], pal[5], pal[6], pal[7]];
    let focal = [pal[8], pal[9], pal[10], pal[11]];
    let ink = [pal[12], pal[13], pal[14], pal[15]];

    for px in img.chunks_exact_mut(4) {
        px.copy_from_slice(&bg);
    }

    let mut bmin = [f64::INFINITY; 3];
    let mut bmax = [f64::NEG_INFINITY; 3];
    for vi in 0..num_verts {
        for k in 0..3 {
            let v = v_slice[vi * 3 + k] as f64;
            if v < bmin[k] {
                bmin[k] = v;
            }
            if v > bmax[k] {
                bmax[k] = v;
            }
        }
    }
    let center = [
        0.5 * (bmin[0] + bmax[0]),
        0.5 * (bmin[1] + bmax[1]),
        0.5 * (bmin[2] + bmax[2]),
    ];
    let diag = (((bmax[0] - bmin[0]).powi(2)
        + (bmax[1] - bmin[1]).powi(2)
        + (bmax[2] - bmin[2]).powi(2))
    .sqrt())
    .max(1e-3);

    let qw = w / 2;
    let qh = h / 2;
    let scale = (qw.min(qh) as f64) * 0.72 / diag;

    let mut zbuf = vec![f64::INFINITY; w * h];
    let mut shade_buf = vec![0.0_f32; w * h];
    let mut pid_buf = vec![0u32; w * h];

    let light_dir = norm3([-0.45, -0.60, 0.66]);

    for quad in 0..4usize {
        let ox = (quad % 2) * qw;
        let oy = (quad / 2) * qh;
        let cx = (ox as f64) + (qw as f64) * 0.5;
        let cy = (oy as f64) + (qh as f64) * 0.5;

        for ti in 0..num_tris {
            let i0 = t_slice[ti * 3] as usize;
            let i1 = t_slice[ti * 3 + 1] as usize;
            let i2 = t_slice[ti * 3 + 2] as usize;
            if i0 >= num_verts || i1 >= num_verts || i2 >= num_verts {
                continue;
            }
            let p0 = [
                v_slice[i0 * 3] as f64,
                v_slice[i0 * 3 + 1] as f64,
                v_slice[i0 * 3 + 2] as f64,
            ];
            let p1 = [
                v_slice[i1 * 3] as f64,
                v_slice[i1 * 3 + 1] as f64,
                v_slice[i1 * 3 + 2] as f64,
            ];
            let p2 = [
                v_slice[i2 * 3] as f64,
                v_slice[i2 * 3 + 1] as f64,
                v_slice[i2 * 3 + 2] as f64,
            ];
            let n_world = norm3(cross3(sub3(p1, p0), sub3(p2, p0)));
            let ndotl = dot3(n_world, light_dir).abs();
            let lambert = (0.38 + 0.62 * ndotl) as f32;

            let (x0, y0, z0) = project_view(p0, center, scale, quad);
            let (x1, y1, z1) = project_view(p1, center, scale, quad);
            let (x2, y2, z2) = project_view(p2, center, scale, quad);

            let sx0 = cx + x0;
            let sy0 = cy + y0;
            let sx1 = cx + x1;
            let sy1 = cy + y1;
            let sx2 = cx + x2;
            let sy2 = cy + y2;

            let area = (sx1 - sx0) * (sy2 - sy0) - (sx2 - sx0) * (sy1 - sy0);
            if area.abs() < 1e-6 {
                continue;
            }
            let inv_area = 1.0 / area;

            let min_px = (sx0.min(sx1).min(sx2).floor() as isize).max(ox as isize) as usize;
            let max_px =
                (sx0.max(sx1).max(sx2).ceil() as isize).min((ox + qw - 1) as isize) as usize;
            let min_py = (sy0.min(sy1).min(sy2).floor() as isize).max(oy as isize) as usize;
            let max_py =
                (sy0.max(sy1).max(sy2).ceil() as isize).min((oy + qh - 1) as isize) as usize;
            if min_px > max_px || min_py > max_py {
                continue;
            }

            let part = p_slice[ti].max(1);
            for py in min_py..=max_py {
                let fy = (py as f64) + 0.5;
                for px in min_px..=max_px {
                    let fx = (px as f64) + 0.5;
                    let w0 = ((sx1 - fx) * (sy2 - fy) - (sx2 - fx) * (sy1 - fy)) * inv_area;
                    let w1 = ((sx2 - fx) * (sy0 - fy) - (sx0 - fx) * (sy2 - fy)) * inv_area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= -1e-5 && w1 >= -1e-5 && w2 >= -1e-5 {
                        let z = w0 * z0 + w1 * z1 + w2 * z2;
                        let idx = py * w + px;
                        if z < zbuf[idx] {
                            zbuf[idx] = z;
                            shade_buf[idx] = lambert;
                            pid_buf[idx] = part;
                        }
                    }
                }
            }
        }
    }

    // Branchless SSAO-lite & silhouette pass
    let sil_thresh = diag * 0.045;
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let idx = y * w + x;
            let pid = pid_buf[idx];
            if pid == 0 {
                continue;
            }
            let zc = zbuf[idx];
            let n_pids = [
                pid_buf[idx - 1],
                pid_buf[idx + 1],
                pid_buf[idx - w],
                pid_buf[idx + w],
            ];
            let n_zs = [
                zbuf[idx - 1],
                zbuf[idx + 1],
                zbuf[idx - w],
                zbuf[idx + w],
            ];
            let is_part_border =
                n_pids[0] != pid || n_pids[1] != pid || n_pids[2] != pid || n_pids[3] != pid;
            let mut occl = 0.0_f64;
            let mut depth_jump = false;
            for k in 0..4 {
                if n_zs[k].is_finite() {
                    let dz = zc - n_zs[k];
                    occl += (dz / (diag * 0.08)).clamp(0.0, 1.0);
                    if dz.abs() > sil_thresh {
                        depth_jump = true;
                    }
                }
            }
            let out_off = idx * 4;
            if is_part_border || depth_jump {
                img[out_off..out_off + 4].copy_from_slice(&ink);
            } else {
                let ao = (1.0 - 0.16 * (occl as f32)).clamp(0.45, 1.0);
                let gain = (shade_buf[idx] * ao).clamp(0.25, 1.05);
                let base = if focal_part_id > 0 && pid == focal_part_id {
                    focal
                } else {
                    solid
                };
                img[out_off] = ((base[0] as f32) * gain).min(255.0) as u8;
                img[out_off + 1] = ((base[1] as f32) * gain).min(255.0) as u8;
                img[out_off + 2] = ((base[2] as f32) * gain).min(255.0) as u8;
                img[out_off + 3] = base[3];
            }
        }
    }

    // Subtle quadrant divider hairlines
    let mid_x = qw;
    let mid_y = qh;
    for y in 0..h {
        let off = (y * w + mid_x) * 4;
        img[off..off + 4].copy_from_slice(&ink);
    }
    for x in 0..w {
        let off = (mid_y * w + x) * 4;
        img[off..off + 4].copy_from_slice(&ink);
    }
    0
}
