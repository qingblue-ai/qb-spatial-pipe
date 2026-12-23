---
license: Apache License 2.0
language: [en]
tags: [qwen4, moe, gguf, 512k, benchmarks, monographs, qingblue]
---

# QingBlue `Qwen4-35B-A3B-ZeroSpine-512K` (v1.3.0) · 1+14 Optimization Monograph Index

[<- Back to Repository README](../../README_EN.md) · [Chinese Monograph Index (ZH) ->](../zh/INDEX.md) · [Flagship ModelScope Hub](https://modelscope.cn/models/qingblue-ai/Qwen4-35B-A3B-ZeroSpine-512K) · [Flagship Hugging Face Hub](https://huggingface.co/qingblue-ai/Qwen4-35B-A3B-ZeroSpine-512K) · [Web Monograph Column](https://qing.blue/blog/monographs/)

This companion repository (`qb-spatial-pipe`) bundles the `1` directly applicable monographs locally; the complete `1+14` flagship suite is published in [`qingblue-ai/Qwen4-35B-A3B-ZeroSpine-512K`](https://github.com/qingblue-ai/Qwen4-35B-A3B-ZeroSpine-512K) and at [`https://qing.blue/blog/monographs/`](https://qing.blue/blog/monographs/).

Every standalone monograph follows a unified **six-section engineering structure** so every claim over vanilla `Qwen4-35B-A3B` is backed by first-principles math, falsified negative results, and offline `bwrap --unshare-net` reproduction commands:
1. **Verified Effect & Head-to-Head Metrics vs. Vanilla**
2. **Vanilla Bottleneck & First-Principles Root Cause**
3. **Mathematical Theory & Physical-Systems Law**
4. **Core Engineering Technique & Clean-Room Optimization**
5. **Pitfalls & Falsified Negative Results Ledger**
6. **Air-Gapped Verification Protocol & 30-Second Reproducibility**

## Three Core Release Pillars (`v1.3.0`)

- **Pillar I · Publishable Central-Brain Exoskeleton & Closed-Kernel Architecture Whitepapers (`M09`, `M11`, `M12`, `M13`, `M04`, `M03`)**: Ships the zero-dependency `2,029`-LOC `qb_cortex_lite.py` neuro-symbolic runtime exoskeleton (pinned-slot Token-198 `bwrap` AST math `0`-KV-recompute splice lifting sandbox math/repair from `78.13%` to **`96.88%`** vs `Gemini 4 Neon` `87.50%`, `HumanEval+` **`93.29%`**, `LCBv6` **`61.22%`** (`30/49`, `Easy 16/16 = 100.0%`, `Medium 10/16 = 62.5%` via `v1.3.1` zero-oracle `bwrap` smoke + 1-hop repair), `RULER 512K` **`100.0%`** @ **`509.60x`** splice) paired with first-bifurcation Step-DPO and gauge-invariant `Q_R` KnOTS-TIES.
- **Pillar II · 7x24 Real-Production Multi-Slot & Speculative Micro-Architecture (`M05`, `M06`, `M07`, `M10`, `M14`)**: Every kernel fix and falsified pitfall comes from live multi-slot production: `-95.00%` (`20.0x`) NVMe `--ple` read-amplification suppression (`24,678.72 MiB -> 1,234.30 MiB`), `20.08 GiB` pure-GPU `512K` on 1x 24GB GPU, `105.95-142.63 tok/s` across `4-6` slots on 2x 16GB SM70 V100, and zero-GPU Rust `Spatial-IR` (`371,529+` salted 13-grams `0.00%` overlap).
- **Pillar III · Air-Gapped Head-to-Head vs. Closed Flagships (`M01`, `M02`, `M08`)**: Verified inside `bwrap --unshare-net` (`T=0.0`): **`82.65` vs `Claude Sonnet 5.5` `78.84`** (Tier-0 `256K`), **`84.78` vs `80.12` OEC** (Tier-1 `N=120`, `90.00%` Pass@1, `15/15` SQL, `100.28 tok/s`, `0.0 ms` LoRA tax), and **`0.0000%` 18-language CJK bleed** (`1.224e-16` code leak).

## Master Optimization & Central-Brain Whitepaper Matrix (`M01`..`M14`)

| ID | Standalone Monograph | Vanilla Bottleneck | Verified `ZeroSpine-512K` / Central-Brain Gain | Code / Artifact |
| :---: | :--- | :--- | :--- | :---: |
| **`M10`** | [**Zero-Crate Rust Spatial-IR 3D Kernel, 1-Command Turnkey UX & 4-Gate Cleanroom Delivery**](./M10-spatial-ir-and-cleanroom-turnkey.md) | 12 manual flags + fragile shard symlinks; free-form CAD breaks topology & WebGL crashes headless servers | **0-crate 1s Rust kernel (volume=960.0, FFI rc=-2), 0-GPU 4-view blueprint, 1-cmd CLI, 0.00% 371,529+ 13-gram leak** | `qb_spatial_cli.py` |

## Seven Air-Gapped Historical Frontier Head-to-Head Suites (`bwrap --unshare-net` & Encrypted Enclave)

| Suite ID | Evaluation Protocol & Domain Scope | Scale / Context | `ZeroSpine-512K` / `+Central Brain` | Frontier Reference Baseline | Verified Win Margin |
| :---: | :--- | :---: | :---: | :---: | :---: |
| **`HIST-01`** | `Tier-0` Air-Gapped `256K` Sandbox Coding (`bwrap`) | `N=24` tasks | **`82.65` OEC** | `Claude Sonnet 5.5` (`78.84` OEC) | **`+3.81` OEC** |
| **`HIST-02`** | `Tier-1` 8-Domain 4-Tier Enclave Signoff (`AES-256-GCM ext32`) | `N=120` (`0` 13-gram leak) | **`84.78` OEC (`108/120 = 90.0%`)** | `Claude Sonnet 5.5` (`80.12`) / Control (`79.23`) | **`+4.66` / `+5.55` OEC (`+18.68` Algo)** |
| **`HIST-03`** | `Tier-2` Single-24GB Pure-GPU `512K` 3-Hop Repo Bug Repair | `452,005` prompt tokens (`cmoe=0`) | **`100%` Pass (`20.084 GiB`, `60.65 tok/s`)** | Standard `35B` Quantized Serving (`CUDA_OOM`) | **Only Pure-GPU `512K` on 24GB** |
| **`HIST-04`** | Adversarial Math & DAG Anti-Overthinking Symbiotic Suite | `N=8` (incl. `3` truncation traps) | **`96.88%`** (`TRN` early-stop alone: `78.13%`) | `Gemini 4 Neon` (`87.50%`) | **`+9.38 pp` (rescued `0% -> 83.33%`)** |
| **`HIST-05`** | `OOD-1..4` WebGL2 Framebuffer RLVR & Zero-Pronoun 6-Slot Blind | `16` paired cross-family votes | **`75.72` mean** (`OOD-2: 72.50`, `OOD-3: 79.50`) | `Gemini 4 Neon/Carbon` (`67.69`; `OOD-2: 33.25`) | **`+8.03` (`+39.25` Voronoi `4:0:0`)** |
| **`HIST-06`** | Systems Concurrency & Fault-Resilience Hard Slice (`dv2_sys_03`) | End-to-end `bwrap` execution | **Double-Kill Victory** | `Gemini 4 Neon` (`85.30`) & `Carbon` (`85.26`) | **`+30.94` OEC over Neon & Carbon** |
| **`HIST-07`** | `Spatial-IR` 80-Call Blind Arena & Bitemporal 2-Hop `ATMS` | `80` calls (`64 AB/BA`) / `N=66` 3-turn | **`Elo +151.08` (`7W/9T/0L`) · `Pass^3 100.0%`** | Baseline (`Elo +61.59` · `Pass^3 9.09%`) | **`+89.49` Elo · `+90.91 pp` `Pass^3`** |
