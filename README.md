# iced-nostd

A `no_std` fork of [iced](https://github.com/iced-rs/iced) **0.14.0** (`iced_core`,
`iced_widget`, and reduced versions of `iced_graphics` and `iced_runtime`), ready to
run on microcontrollers without an operating system. The main target is the
**ESP32-C2**. A renderer based on
[`embedded-graphics`](https://github.com/embedded-graphics/embedded-graphics) is
planned; this repository is the foundation for it.

| Crate | Upstream | What it is |
|---|---|---|
| `iced_core` | `iced/core` | Base types: layout, events, `Widget`, `Element`, `Renderer` traits, themes |
| `iced_graphics` | `iced/graphics` (reduced) | Backend-agnostic 2D geometry (`Path`, `Frame`, `Stroke`, `Fill`, gradients, caches) used by `canvas` |
| `iced_widget` | `iced/widget` | Built-in widgets (button, text, slider, scrollable, text_input, canvas...) |
| `iced_futures` | `iced/futures` (rewritten) | `Subscription` (timers, events, streams) without an executor or atomics |
| `iced_runtime` | `iced/runtime` (reduced) | `UserInterface`, `Task` and a `Program`/`Instance` driver that polls tasks and subscriptions |
| `examples/smoke` | new | Bare-metal binary that links the whole stack for `riscv32imc-unknown-none-elf` |

The git history starts with a clean import of upstream (`731c1f6`, tag `0.14.0`,
commit `3997291f`). Every change made by the fork comes after it, so
`git diff 731c1f6` shows exactly what the fork changes. (`iced_graphics` and
`canvas` were imported later from the same tag.)

## Installation

The crates are published on crates.io as `iced_nostd_core`, `iced_nostd_graphics`,
`iced_nostd_runtime` and `iced_nostd_widget`, but their library names stay
`iced_core`, `iced_graphics`, `iced_runtime` and `iced_widget`, so code written for
upstream iced imports them unchanged:

```toml
[dependencies]
iced_nostd_core = "0.1"
iced_nostd_widget = "0.1"
```

```rust
use iced_core::Element;
use iced_widget::button;
```

## Why a fork?

The ESP32-C2 has a `riscv32imc` core:

- **no `std`** (`no_std` + `alloc`);
- **no atomic compare-and-swap** (the `A` extension is missing). This means
  `alloc::sync::Arc`, `OnceLock`, `LazyLock`, `AtomicU64::fetch_add`, `bytes` and
  `smol_str` are either unavailable or do not compile;
- **no FPU**, so the `f32` math functions (`floor`, `sqrt`, `sin`...) do not exist in `core`;
- **~272 KB of SRAM**.

## Changes from upstream

### `iced_core`
- `#![no_std]` + `alloc`. The optional `std` feature only adds conveniences on the host
  (a real clock).
- **Custom `time::Instant`** (microseconds, `u64`). Without `std`, `Instant::now()`
  returns a *frame clock* that your main loop updates with `time::set_now(...)`. This
  keeps the library free of `unsafe` code and independent of any HAL.
- **`Rc` instead of `Arc`** (`Theme::Custom`, `image::Allocation`,
  `text::editor::Action::Paste`, `widget::operation::map`). The `widget::Operation`
  trait no longer requires `Send`.
- **Custom `Bytes`**: points to `'static` data without copying it, which is ideal for
  assets stored in flash, or shares heap memory through `Rc`.
- **Custom `SmolStr`**: strings of up to 22 bytes are stored inline; longer ones in `Rc<str>`.
- **`Animation` reimplemented** without `lilt`, keeping the same API (`Easing`, `go`,
  `interpolate`, `repeat`, `auto_reverse`...).
- **Precomputed extended palettes** (`theme/palette/generated.rs`) instead of
  `LazyLock`: no startup cost, and they live in flash. A test checks that they are up to
  date. To regenerate them, run
  `ICED_REGENERATE_PALETTES=1 cargo test -p iced_nostd_core --features std generated_palettes`.
- Float math goes through `num-traits` + `libm`.
- New **`float`** module: `min`, `max`, comparisons, and additions that skip a zero
  operand, done on the bits of the `f32` with integer instructions. Layout and hit
  testing (`Limits`, `Padding`, `Rectangle`, `Size`, `layout::Node`) use it instead of
  the software float routines ([ADR 0003](docs/adr/0003-cheaper-frames-without-an-fpu.md)).
  On targets with an FPU it uses the plain `f32` operations instead: detected on
  `aarch64`, ARM `eabihf` and x86; enable the **`fpu`** feature for RISC-V cores with
  the `F` extension, the ESP32/ESP32-S3, or an FPU enabled with `-C target-feature`
  ([ADR 0004](docs/adr/0004-native-floats-where-there-is-an-fpu.md)).
- Unique IDs (`widget::Id`, `window::Id`, `image::Id`, cache groups) use the new public
  `counter::Counter`. It uses `fetch_add` when the target has CAS, and a load followed by
  a store otherwise.
- `image::Handle` no longer accepts file paths. It has three variants: `Bytes` (encoded),
  `Rgba`, and the new `Raw { format, .. }` with
  `Format::{Rgb565Le, Rgb565Be, Rgb888, Gray8, BinaryColor, Rgba8888}`, so the renderer
  can use the display's native pixel format directly.
- Removed: `svg`, `window::{settings, icon, screenshot}`, file drag-and-drop events,
  `renderer::Headless`, and theme detection through `ICED_THEME`.
- The null renderer (`()`) is always compiled, not only in debug builds, so it can be
  used for tests and on-target checks.

### `iced_graphics`
- Only the `geometry` module (plus `cache` and `gradient`) remains. Paths are built with
  [`lyon_path`](https://docs.rs/lyon_path), which works without `std`.
- Removed: compositors, layers, meshes, damage tracking, `cosmic-text` shaping (including
  `geometry::Text::draw_with`, so renderers draw canvas text natively), image decoding,
  SVG, and the GPU packing of gradients.

### `iced_widget`
- Depends only on `iced_core`, plus `iced_graphics` when the `canvas` feature is enabled.
- **No default `Theme`/`Renderer` type parameters**, because there is no default renderer.
  Define aliases in your app (or in the future renderer crate):
  ```rust
  pub type Element<'a, Message> =
      iced_widget::core::Element<'a, Message, iced_widget::Theme, MyRenderer>;
  ```
- `canvas` is behind the `canvas` feature, and `image` (with `image::Viewer`) is behind
  the `image` feature.
- Removed: `shader`, `svg`, `qr_code`, `markdown` and `lazy`.
- Available widgets: `button`, `canvas`, `checkbox`, `column`/`row`/`grid`/`stack`,
  `container`, `combo_box`, `float`, `image`, `keyed_column`, `mouse_area`, `pane_grid`,
  `pick_list`, `pin`, `progress_bar`, `radio`, `responsive`, `rule`, `scrollable`,
  `sensor`, `slider`, `vertical_slider`, `space`, `table`, `text`/`rich_text`,
  `text_input`, `text_editor`, `themer`, `toggler` and `tooltip`.

### `iced_futures`
- Rewritten for targets without atomic compare-and-swap (ESP32-C2/C3): no executors,
  channels, `Arc` or `FuturesUnordered`. Shared state is `Rc`/`RefCell`.
- **`Subscription`** with the upstream API (`none`, `batch`, `map`, `filter_map`, `with`,
  `run`, `run_with`, recipes identified by hash) and a `Tracker` that starts, keeps and
  stops their streams as the subscription changes.
- Built-ins: `time::every` and `time::sleep` (driven by the frame clock, see
  `iced_core::time::set_now`), `event::listen`, `listen_with`, `listen_raw` (without a
  window id) and `keyboard::listen`, `on_key_press`, `on_key_release`.

### `iced_runtime`
- `UserInterface` (layout, events and drawing) is kept as is, plus
  `UserInterface::rebuild`, which reuses the layout stored in the `Cache` when the view
  did not change.
- **`Task`** is back with the upstream API (`none`, `done`, `perform`, `run`, `future`,
  `stream`, `batch`, `map`, `then`, `chain`, `collect`, `discard`, `abortable`,
  `and_then`, `map_err`) and the widget operation tasks (`widget::operation::focus`,
  `focus_next`, `is_focused`, `scroll_to`, `select_all`...). `Action` only keeps
  `Output` and `Widget`.
- New **`Program`** trait (`update` returns a `Task`, optional `subscription`, `view`,
  `theme`) and **`Instance`** driver:
  - `queue_event` accepts `Event::Touch` and updates the cursor. iced widgets use the
    cursor position for touch input too. The cursor is forgotten after `FingerLifted`;
  - `update` processes the queued events and messages, and polls the running tasks and
    subscriptions with a no-op waker (no executor needed: they are polled again on the
    next update);
  - `poll(cx)` polls them with a real waker and `next_wakeup` returns the next redraw or
    timer deadline, for async main loops (e.g. an Embassy task);
  - `run` starts a task, e.g. at boot;
  - `is_redraw_needed` and `next_redraw` tell you when to redraw, so you can save CPU and
    power or sleep until the next frame;
  - `redraw` emits `RedrawRequested(now)` (for animations and blinking cursors), then draws;
  - the layout is only computed again after something that may change the view: a
    message, `program_mut` or `resize`. Events that produce no message (a finger moving
    over the screen) and animation frames reuse it. `view` must therefore depend only on
    the program; if it reads anything else, call `program_mut` when that changes;
  - `publish` injects messages from timers, sensors, the network...;
  - `operate` applies widget operations, e.g. focusing a `text_input`.
- Removed: windows, the system clipboard and font loading.

## Usage on the ESP32-C2 (sketch)

```rust
#![no_std]
#![no_main]
extern crate alloc;

use iced_core::{clipboard, time::{self, Instant}};
use iced_runtime::{Instance, Program};

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_alloc::heap_allocator!(size: 96 * 1024);

    let mut renderer = /* future embedded-graphics renderer */;
    let mut instance = Instance::new(App::default(), iced_core::Size::new(320.0, 240.0));

    loop {
        let now = Instant::from_micros(
            esp_hal::time::Instant::now().duration_since_epoch().as_micros(),
        );
        time::set_now(now);

        // touch panel / buttons / encoder -> iced_core::Event
        while let Some(event) = poll_input() {
            instance.queue_event(event);
        }

        // processes events and messages, and polls tasks and subscriptions
        instance.update(&mut renderer, &mut clipboard::Null);

        if instance.is_redraw_needed(now) {
            instance.redraw(now, &mut renderer, &mut clipboard::Null);
            renderer.flush(&mut display); // send the framebuffer / dirty regions
        }
    }
}
```

Tasks and subscriptions work like upstream iced:

```rust
use iced_runtime::futures::{Subscription, time};
use iced_runtime::{Program, Task};

impl Program for App {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Connect => Task::perform(connect(self.network.clone()), Message::Connected),
            Message::Tick(_now) => { self.seconds += 1; Task::none() }
            // ...
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        time::every(Duration::from_secs(1)).map(Message::Tick)
    }
    // view, theme...
}
```

With an async executor such as Embassy, call `instance.poll(cx)` from your UI task and
wait for it, your input, or `instance.next_wakeup()` (timers), then `update` and
`redraw` as above.

`examples/smoke` shows a complete app (slider, toggler, checkbox, progress bar, canvas
gauge, button) running on the null renderer. It links for
`riscv32imc-unknown-none-elf` at about **83 KB of `.text` + 19 KB of `.rodata`** in
release (`opt-level = "s"`, LTO). About 15 KB of that is the canvas and `lyon_path`.

## Guide for the future `embedded-graphics` renderer

A renderer needs to implement:

1. **`iced_core::Renderer`**:
   - `fill_quad`: a rectangle with a `Border` (radius, width, color). The `Shadow` can be
     ignored.
   - `start_layer`/`end_layer`: a stack of clip rectangles.
   - `start_transformation`/`end_transformation`: in practice only translation, which
     `scrollable` uses.
   - `reset`.
   - `allocate_image`: it can simply call the callback with
     `Err(image::Error::Unsupported)`.
2. **`iced_core::text::Renderer`**:
   - `type Font`: e.g. a wrapper around `&'static MonoFont`, or `iced_core::Font` mapped
     to monospace fonts.
   - `type Paragraph`: measurement and layout with monospace metrics (`min_bounds`,
     `hit_test`, `grapheme_position`, line wrapping).
   - `type Editor`: if `type Font = iced_core::Font` and `text_editor` is not used, it can
     start as `()`, which already implements the trait.
   - `fill_paragraph` and `fill_text`.
   - The icon constants (`CHECKMARK_ICON` and friends), which can be ASCII characters of
     the font.
3. Optional, with the `image` feature: **`iced_core::image::Renderer`**. Map
   `Handle::Raw { format: Rgb565Le, .. }` to embedded-graphics' `ImageRaw`, and
   `Handle::Bytes` to BMP/QOI (`tinybmp`/`tinyqoi`).
4. Optional, with the `canvas` feature: **`iced_graphics::geometry::Renderer`**, with a
   `frame::Backend`:
   - Record or rasterize `Path`s by flattening them with
     `lyon_path::iterator::PathIterator::flattened` on `path.raw().iter()`.
   - Map `Stroke` and `Fill` to embedded-graphics `PrimitiveStyle`, or to a scanline fill.
   - Draw `geometry::Text` with the same fonts as `text::Renderer`.
   - The `Cached` geometry type can be a `Rc<[Primitive]>`, so unchanged canvases are not
     recomputed.

Tips for the ESP32-C2:
- **RAM**: an RGB565 framebuffer for 320×240 takes 150 KB. Prefer drawing in
  strips/tiles, or only in dirty regions, using `DrawTarget::fill_contiguous` on the
  display.
- **Floats**: iced's layout uses `f32`, which is software-emulated here. Convert to
  integers at the renderer boundary, and avoid calling `view()` unnecessarily by
  checking `is_redraw_needed`. In your own widgets, `iced_core::float` compares
  and adds without the software routines (and uses the FPU where there is one: see
  the `fpu` feature). For `canvas`, use `canvas::Cache` so paths are only
  rebuilt when they change.
- **Colors**: `Color` stores linear `f32` channels in 0..1. Convert to `Rgb565` once, and
  consider a `Theme::custom` with few colors.
- Use `iced_core::Bytes::from_static(include_bytes!(..))` so assets are not copied from
  flash into RAM.

## Development

```sh
# host tests
cargo test --workspace --features iced_nostd_widget/image,iced_nostd_widget/advanced,iced_nostd_widget/canvas
cargo test --workspace --features iced_nostd_core/std

# checks for the ESP32-C2 target
cargo check -p iced_nostd_futures -p iced_nostd_runtime --target riscv32imc-unknown-none-elf
cargo check -p iced_nostd_widget --target riscv32imc-unknown-none-elf --features image,advanced,canvas
cargo build -p smoke --release --target riscv32imc-unknown-none-elf
```

`rust-toolchain.toml` installs the `riscv32imc-unknown-none-elf` target. CI
(`.github/workflows/ci.yml`) runs formatting, tests and the bare-metal link.

### Syncing with upstream
The fork's changes are isolated after the import commit. To update to a new upstream
version:

1. Import the new upstream version into a branch.
2. Apply `git diff 731c1f6 HEAD -- core graphics widget runtime`, and resolve conflicts.
3. Validate with the tests and the palette regeneration script.

## License

MIT, like iced. See [LICENSE](LICENSE).
