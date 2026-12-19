# 3. Cheaper frames without an FPU

Date: 2026-12-19

## Status

Accepted, amended by [ADR 0004](0004-native-floats-where-there-is-an-fpu.md)

## Context

On the ESP32-C2/C3 (`riscv32imc`, no FPU) every `f32` operation is a
software routine. After the renderer stopped using floats to record a frame
(`iced_embedded_graphics`, ADR 0031), what was left of a frame was mostly
this fork's view, layout and event code.

An instruction count of the round thermostat of `iced_embedded_graphics`
(`examples/round-app`, about 30 widgets), built for `riscv32im` with the
firmware's profile and run in an emulator, showed for a frame in which a
finger drags the gauge (343 000 instructions, without presenting):

- the layout ran twice, about 27 000 instructions each: once to deliver the
  touch event, once more to draw, because `Instance` built every
  `UserInterface` from scratch. A touch sample that changed nothing still
  cost 72 000 instructions, half of them layout, and the panel is polled
  every 10 ms;
- 40 % of the instructions were in `iced_core` and `iced_widget`, and two
  thirds of those in software float routines called from a few helpers:
  `Limits::shrink` (590 instructions per call), `Padding::fit` (840),
  `Rectangle::intersection` (740), `Limits::resolve`. `f32::min` and
  `f32::max` compile to calls to `fminimum_numf`/`fmaximum_numf`, about 70
  instructions each, more than an addition (about 45); and most additions
  had a zero operand (a padding, an offset or a minimum size of zero).

## Decision

- `iced_core::float` does the common `f32` operations on the bits of the
  values: `min`, `max`, `lt`, `le`, `gt`, `ge` compare integers, `add` and
  `sub` return the other operand when one is `0.0`, and `half` decrements
  the exponent. They return what the `f32` operations return (a test
  checks it against them, with zeros, subnormals, infinities and `NaN`),
  except for the sign of a zero. `Limits`, `Padding`, `Rectangle`
  (`intersection`, `contains`), `Size`, `layout::Node` and `Layout` use
  them. Other code keeps the usual operators; it can move to the module
  when a profile shows it matters.
- The zero test of `add` and `sub` only matches `0.0`: a test for both
  zeros is turned back into a float comparison (`__eqsf2`) by LLVM, which
  made frames slower than before.
- `user_interface::Cache` keeps the layout next to the widget state, and
  `UserInterface::rebuild` reuses it when the bounds are the same.
  `UserInterface::build` computes the layout as before.
- `Instance` uses `rebuild` unless the view may have changed since the
  layout was computed: after a message was given to `Program::update`,
  after `program_mut`, when the user interface reports `State::Outdated`,
  and at startup. This is what upstream iced does by keeping one
  `UserInterface` alive between messages; here it cannot be kept, because
  it borrows the program and the crates forbid `unsafe` code. `view` and
  the widget tree diff still run for every `UserInterface`.

## Consequences

- Instructions per frame of the round thermostat, without presenting
  (the extra widgets tour in parentheses):

  | Frame | Before | After |
  |---|---|---|
  | Touch sample that changes nothing | 72 000 (183 000) | 33 000 (67 000) |
  | Finger dragging a widget, with redraw | 343 000 (613 000) | 289 000 (477 000) |
  | Redraw after a message (timer tick) | 278 000 (409 000) | 262 000 (385 000) |

  Animation frames (a redraw request without a message) skip the layout as
  well. What is left of a redraw is mostly the renderer recording
  primitives.
- `Program::view` must depend only on the program. A view that reads
  something else (a clock, a static) kept its layout and its text up to
  date before, as long as something caused a redraw; now it needs
  `program_mut` (or a message) when that changes.
- Results of the layout are the same: the golden snapshots and the touch
  tests of `iced_embedded_graphics` pass unchanged against this version.
- About 2.4 KB more `.text` in the bare-metal smoke binary, almost all of
  it the inlined helpers. Calling them out of line would cost 0.15 KB and
  give back a quarter of the float savings.
- The helpers only pay off without an FPU. With one they cost a few integer
  instructions more than the native operation, which is not measurable in
  a layout.
