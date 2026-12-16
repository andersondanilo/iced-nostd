//! A bare-metal smoke test for the `no_std` iced stack.
//!
//! It builds and links a small application for `riscv32imc-unknown-none-elf`
//! (the target of the ESP32-C2) using the null renderer of `iced_core`. It does
//! not depend on any HAL, so it does not actually run on a device; its purpose
//! is to prove that the whole stack links without `std`, without atomic
//! compare-and-swap and without a floating point unit.
//!
//! ```sh
//! cargo build -p smoke --release --target riscv32imc-unknown-none-elf
//! ```
#![no_std]
#![no_main]

extern crate alloc;

use iced_core::clipboard;
use iced_core::mouse;
use iced_core::time::{self, Instant};
use iced_core::touch;
use iced_core::{Color, Element, Event, Length, Point, Rectangle, Size};
use iced_runtime::{Instance, Program, Task};
use iced_widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced_widget::{
    Theme, button, center, checkbox, column, progress_bar, row, slider, text,
    toggler,
};

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

struct Thermostat {
    target: f32,
    heating: bool,
    eco: bool,
    log: String,
}

#[derive(Debug, Clone)]
enum Message {
    TargetChanged(f32),
    HeatingToggled(bool),
    EcoToggled(bool),
    Reset,
}

impl Program for Thermostat {
    type Message = Message;
    type Theme = Theme;
    type Renderer = ();

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TargetChanged(target) => self.target = target,
            Message::HeatingToggled(heating) => self.heating = heating,
            Message::EcoToggled(eco) => self.eco = eco,
            Message::Reset => {
                self.target = 21.0;
                self.log.clear();
            }
        }

        self.log.push('.');

        Task::none()
    }

    fn view(&self) -> Element<'_, Message, Theme, ()> {
        center(
            column![
                text!("Target: {:.1} C", self.target).size(20),
                slider(10.0..=30.0, self.target, Message::TargetChanged)
                    .step(0.5_f32),
                progress_bar(10.0..=30.0, self.target),
                iced_widget::canvas(Gauge { value: self.target })
                    .width(Length::Fill)
                    .height(60),
                row![
                    toggler(self.heating)
                        .label("Heating")
                        .on_toggle(Message::HeatingToggled),
                    checkbox(self.eco)
                        .label("Eco")
                        .on_toggle(Message::EcoToggled),
                ]
                .spacing(10),
                button(text("Reset")).on_press(Message::Reset),
            ]
            .spacing(8)
            .width(Length::Fill),
        )
        .padding(10)
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

/// A canvas drawing a half-circle gauge.
struct Gauge {
    value: f32,
}

impl canvas::Program<Message, Theme, ()> for Gauge {
    type State = canvas::Cache<()>;

    fn draw(
        &self,
        cache: &Self::State,
        renderer: &(),
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<()>> {
        let geometry =
            cache.draw(renderer, bounds.size(), |frame: &mut Frame<()>| {
                let center = Point::new(frame.width() / 2.0, frame.height());
                let radius = frame.height() - 4.0;
                let ratio = (self.value - 10.0) / 20.0;

                let background = Path::new(|path| {
                    path.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: iced_core::Radians::PI,
                        end_angle: iced_core::Radians(
                            2.0 * core::f32::consts::PI,
                        ),
                    });
                });

                let needle = Path::line(
                    center,
                    center
                        + iced_core::Vector::new(
                            -radius * libm::cosf(ratio * core::f32::consts::PI),
                            -radius * libm::sinf(ratio * core::f32::consts::PI),
                        ),
                );

                frame.stroke(
                    &background,
                    Stroke::default().with_width(4.0).with_color(Color::WHITE),
                );
                frame.stroke(
                    &needle,
                    Stroke::default()
                        .with_width(2.0)
                        .with_color(Color::from_rgb(1.0, 0.3, 0.2)),
                );
                frame.fill_text(canvas::Text {
                    content: "C".into(),
                    position: center,
                    color: Color::WHITE,
                    ..canvas::Text::default()
                });
            });

        vec![geometry]
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut renderer = ();
    let mut instance = Instance::new(
        Thermostat {
            target: 21.0,
            heating: false,
            eco: true,
            log: String::new(),
        },
        // The 320x240 display commonly paired with ESP32-C2 boards
        Size::new(320.0, 240.0),
    );

    let mut micros = 0;

    loop {
        micros += 16_667;
        let now = Instant::from_micros(micros);
        time::set_now(now);

        instance.queue_event(Event::Touch(touch::Event::FingerPressed {
            id: touch::Finger(0),
            position: Point::new(160.0, 120.0),
        }));

        let _ = instance.update(&mut renderer, &mut clipboard::Null);

        if instance.is_redraw_needed(now) {
            instance.redraw(now, &mut renderer, &mut clipboard::Null);
        }
    }
}

mod allocator {
    //! A minimal bump allocator, good enough for a smoke test.
    //!
    //! Use `esp-alloc` (or `embedded-alloc`) in a real application.
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;

    const HEAP_SIZE: usize = 64 * 1024;

    struct Bump {
        heap: UnsafeCell<[u8; HEAP_SIZE]>,
        next: UnsafeCell<usize>,
    }

    // SAFETY: the smoke test is single-threaded and has no interrupts.
    unsafe impl Sync for Bump {}

    unsafe impl GlobalAlloc for Bump {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // SAFETY: single-threaded, see above.
            let next = unsafe { &mut *self.next.get() };
            let start = next.next_multiple_of(layout.align());
            let end = start + layout.size();

            if end > HEAP_SIZE {
                return core::ptr::null_mut();
            }

            *next = end;

            // SAFETY: `start..end` is within the heap.
            unsafe { self.heap.get().cast::<u8>().add(start) }
        }

        unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
    }

    #[global_allocator]
    static ALLOCATOR: Bump = Bump {
        heap: UnsafeCell::new([0; HEAP_SIZE]),
        next: UnsafeCell::new(0),
    };
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
