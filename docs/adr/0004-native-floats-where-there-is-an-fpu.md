# 4. Native floats where there is an FPU

Date: 2026-12-19

## Status

Accepted

Amends [ADR 0003](0003-cheaper-frames-without-an-fpu.md).

## Context

ADR 0003 made `iced_core::float` compare, add and subtract `f32` values
with integer instructions, because on the ESP32-C2/C3 every float operation
is a software routine. The crates are not only for those chips: they also
run on boards with an FPU (ARM64 boards, Cortex-M4F/M7, the ESP32 and
ESP32-S3, RISC-V cores with the `F` extension) and on the host. There, an
`f32::max` or an addition is one instruction, and the integer versions are
several, with branches the compiler cannot vectorise.

Stable Rust only shows part of what a target has to `cfg`: `aarch64`
(and its `softfloat` ABI), the ARM `eabihf` ABI and the x86 `sse` feature
are visible, but the RISC-V `f` feature and the ARM `vfp*` features are not
(they are unstable as `cfg` values), and Xtensa targets have no stable
`cfg` for their FPU at all.

## Decision

- `iced_core::float` has two private implementations with the same
  functions: `soft` (the integer versions of ADR 0003) and `native` (the
  `f32` operations). The public functions forward to one of them, chosen
  at compile time; the API does not change.
- `native` is used on `aarch64` (except `target_abi = "softfloat"`), on
  ARM with `target_abi = "eabihf"`, on `x86`/`x86_64` with SSE, on RISC-V
  with `target_feature = "f"` (once stable Rust shows it), and whenever
  the new **`fpu`** feature is enabled. `soft` is used everywhere else.
- `fpu` is a feature of `iced_core`, forwarded by `iced_widget`,
  `iced_runtime`, `iced_graphics` and `iced_futures`. It only turns the
  FPU on: there is no feature to force the integer versions, because a
  target without an FPU never matches the detection.
- `std` does not imply `fpu`: some `std` targets (soft-float Linux) have
  no FPU.
- `float::uses_fpu()` tells which one a build uses, for tests and logs.
- The renderer's fixed-point code (`iced_embedded_graphics`, ADR 0031 and
  0032) is integer math that is as fast with an FPU, and stays as it is.

## Consequences

- On FPU targets the layout helpers are the plain `f32` operations again;
  on the ESP32-C2/C3 nothing changes (the same instruction counts as in
  ADR 0003).
- Users of RISC-V cores with an FPU, the ESP32/ESP32-S3 (Xtensa), or a
  custom `-C target-feature`, must enable `fpu` to get it. Forgetting it
  is safe: the integer versions give the same results, a little slower.
- Two code paths: the host tests check both against the `f32`
  operations, whichever one the build uses, and CI checks an FPU target
  (`thumbv7em-none-eabihf`) besides `riscv32imc`.
- When stable Rust shows the RISC-V `f` feature, those targets get the
  FPU without the feature, with no change here.
