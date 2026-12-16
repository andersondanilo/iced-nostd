# 2. Tasks and subscriptions without atomics

Date: 2026-12-15

## Status

Accepted

## Context

The runtime reduction (`77672a4`) removed `Task` and never imported
`iced_futures`, so `Program::update` returned nothing and every async
concern (timers, sensors, the network) lived in the application's main loop.
That diverges from upstream iced, makes ports harder and left no way to run
widget operations (e.g. focus a text input) from `update`.

Upstream `Task` and `Subscription` are built on an executor, `futures`
channels, `SelectAll`/`FuturesUnordered`, `AbortHandle` and `Arc`. The main
targets (ESP32-C2/C3, `riscv32imc`) have no atomic compare-and-swap, so all
of these are unavailable, and the crates forbid `unsafe` code, which rules
out hand-written `RawWaker`s.

## Decision

- A new crate, `iced_nostd_futures` (lib `iced_futures`), provides
  `Subscription` with the upstream API, recipes identified by an
  `FxHasher` hash, and a `Tracker` that starts, keeps and stops their
  streams. Runtime events reach recipes through an `Rc<RefCell<VecDeque>>`
  queue. It depends on `futures-core` and `futures-util` (`alloc` only,
  which builds without CAS).
- `iced_runtime` brings back `Task` with the upstream API. `batch` and
  `abortable` are reimplemented without atomics (a round-robin stream set,
  an `Rc<Cell<bool>>` handle). `Action` keeps only `Output` and `Widget`.
  Widget operation tasks are restored.
- `Program::update` returns `Task<Message>` (breaking) and
  `Program::subscription` defaults to none.
- There is no executor. `Instance::update` polls tasks and subscriptions
  with `Waker::noop()` (stable since Rust 1.85), so a plain main loop runs
  them by calling `update` as it already does. Async main loops call
  `Instance::poll(cx)` with their waker and wake up at
  `Instance::next_wakeup()`.
- Timers (`time::every`, `time::sleep`) use the frame clock
  (`iced_core::time`). `every` registers its next deadline with the tracker
  so `next_wakeup` can report it; `sleep` resolves when polled after its
  deadline.
- `Task::done` resolves in the same update (upstream yields once first, for
  executor fairness), and one update runs at most 8 rounds of "poll, then
  update the program" and 16 items per stream.

## Consequences

- Applications use `Task` and `Subscription` like upstream iced on chips
  without atomics, with no executor to set up.
- Polling with a no-op waker costs a poll per running stream per update;
  idle applications with no tasks or subscriptions pay nothing extra.
- About 5.6 KB more `.text` in the bare-metal smoke binary.
- `listen_with` callbacks take no window id (there is one viewport), unlike
  upstream.
- `time::sleep` deadlines are not reported to async main loops; they should
  use their executor's timers inside tasks.
