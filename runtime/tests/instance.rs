//! Drives a small program through [`Instance`] with the null renderer.
use iced_runtime::core::clipboard;
use iced_runtime::core::mouse;
use iced_runtime::core::time::Instant;
use iced_runtime::core::touch;
use iced_runtime::core::{Element, Event, Point, Size};
use iced_runtime::{Instance, Program};
use iced_widget::{Theme, button, column, text};

#[derive(Default)]
struct Counter {
    value: i32,
}

#[derive(Debug, Clone, Copy)]
enum Message {
    Increment,
    Reset,
}

impl Program for Counter {
    type Message = Message;
    type Theme = Theme;
    type Renderer = ();

    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.value += 1,
            Message::Reset => self.value = 0,
        }
    }

    fn view(&self) -> Element<'_, Message, Theme, ()> {
        column![
            button(text("+")).on_press(Message::Increment),
            text(self.value)
        ]
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

fn tap(instance: &mut Instance<Counter>, position: Point) {
    let id = touch::Finger(0);

    instance.queue_event(Event::Touch(touch::Event::FingerPressed {
        id,
        position,
    }));
    instance
        .queue_event(Event::Touch(touch::Event::FingerLifted { id, position }));
}

#[test]
fn touch_presses_button() {
    let mut renderer = ();
    let mut instance =
        Instance::new(Counter::default(), Size::new(240.0, 320.0));

    assert!(instance.is_redraw_needed(Instant::ZERO));
    instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
    assert!(!instance.is_redraw_needed(Instant::ZERO));

    tap(&mut instance, Point::new(2.0, 2.0));

    assert!(instance.update(&mut renderer, &mut clipboard::Null));
    assert_eq!(instance.program().value, 1);
    assert!(instance.is_redraw_needed(Instant::ZERO));

    // The cursor is forgotten after the finger is lifted
    assert_eq!(instance.cursor(), mouse::Cursor::Unavailable);

    // Tapping outside of the button does nothing
    tap(&mut instance, Point::new(200.0, 300.0));
    assert!(!instance.update(&mut renderer, &mut clipboard::Null));
    assert_eq!(instance.program().value, 1);

    instance.publish(Message::Reset);
    assert!(instance.update(&mut renderer, &mut clipboard::Null));
    assert_eq!(instance.program().value, 0);
}

#[test]
fn mouse_clicks_button() {
    let mut renderer = ();
    let mut instance =
        Instance::new(Counter::default(), Size::new(240.0, 320.0));

    instance.queue_event(Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(2.0, 2.0),
    }));
    instance.queue_event(Event::Mouse(mouse::Event::ButtonPressed(
        mouse::Button::Left,
    )));
    instance.queue_event(Event::Mouse(mouse::Event::ButtonReleased(
        mouse::Button::Left,
    )));

    assert!(instance.update(&mut renderer, &mut clipboard::Null));
    assert_eq!(instance.program().value, 1);
}
