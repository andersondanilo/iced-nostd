//! Drives a small program through [`Instance`] with the null renderer.
use iced_runtime::core::clipboard;
use iced_runtime::core::mouse;
use iced_runtime::core::time::Instant;
use iced_runtime::core::touch;
use iced_runtime::core::{Element, Event, Point, Size};
use iced_runtime::{Instance, Program, Task};
use iced_widget::{Theme, button, column, text};

use std::cell::Cell;
use std::rc::Rc;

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

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Increment => self.value += 1,
            Message::Reset => self.value = 0,
        }

        Task::none()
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

/// A program whose button records the status it is drawn with.
struct Styled {
    status: Rc<Cell<Option<button::Status>>>,
}

impl Program for Styled {
    type Message = Message;
    type Theme = Theme;
    type Renderer = ();

    fn update(&mut self, _message: Message) -> Task<Message> {
        Task::none()
    }

    fn view(&self) -> Element<'_, Message, Theme, ()> {
        let status = Rc::clone(&self.status);

        button(text("+"))
            .on_press(Message::Increment)
            .style(move |theme, current| {
                status.set(Some(current));
                button::primary(theme, current)
            })
            .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

#[test]
fn widgets_are_drawn_with_their_status() {
    let status = Rc::new(Cell::new(None));
    let mut renderer = ();
    let mut instance = Instance::new(
        Styled {
            status: Rc::clone(&status),
        },
        Size::new(240.0, 320.0),
    );

    instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
    assert_eq!(status.get(), Some(button::Status::Active));

    instance.queue_event(Event::Mouse(mouse::Event::CursorMoved {
        position: Point::new(2.0, 2.0),
    }));
    instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
    assert_eq!(status.get(), Some(button::Status::Hovered));

    instance.draw(&mut renderer);
    assert_eq!(status.get(), Some(button::Status::Hovered));
}

mod layout_reuse {
    //! The layout is only computed again when the program may have changed.
    use super::*;

    use iced_runtime::core::layout::{self, Layout};
    use iced_runtime::core::renderer;
    use iced_runtime::core::widget::{Tree, Widget};
    use iced_runtime::core::{Length, Rectangle};
    use iced_widget::column;

    /// A widget that counts how many times it is laid out.
    struct Probe(Rc<Cell<usize>>);

    impl Widget<Message, Theme, ()> for Probe {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Shrink, Length::Shrink)
        }

        fn layout(
            &mut self,
            _tree: &mut Tree,
            _renderer: &(),
            _limits: &layout::Limits,
        ) -> layout::Node {
            self.0.set(self.0.get() + 1);

            layout::Node::new(Size::new(10.0, 10.0))
        }

        fn draw(
            &self,
            _tree: &Tree,
            _renderer: &mut (),
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
        }
    }

    #[derive(Default)]
    struct App {
        layouts: Rc<Cell<usize>>,
        value: i32,
    }

    impl Program for App {
        type Message = Message;
        type Theme = Theme;
        type Renderer = ();

        fn update(&mut self, _message: Message) -> Task<Message> {
            self.value += 1;

            Task::none()
        }

        fn view(&self) -> Element<'_, Message, Theme, ()> {
            column![
                button(text("+")).on_press(Message::Increment),
                Element::new(Probe(self.layouts.clone())),
            ]
            .into()
        }

        fn theme(&self) -> Theme {
            Theme::Dark
        }
    }

    fn touch(instance: &mut Instance<App>, event: fn(Point) -> touch::Event) {
        instance.queue_event(Event::Touch(event(Point::new(200.0, 300.0))));
    }

    #[test]
    fn layout_is_reused_until_the_program_changes() {
        let mut renderer = ();
        let mut instance =
            Instance::new(App::default(), Size::new(240.0, 320.0));
        let layouts = instance.program().layouts.clone();
        let id = touch::Finger(0);

        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        assert_eq!(layouts.get(), 1);

        // Events that produce no message, and the frames after them, reuse
        // the layout.
        touch(&mut instance, |position| touch::Event::FingerPressed {
            id: touch::Finger(0),
            position,
        });
        assert!(!instance.update(&mut renderer, &mut clipboard::Null));
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        instance.draw(&mut renderer);
        assert_eq!(layouts.get(), 1);

        // A message may change the view: one layout for the next frame.
        instance.publish(Message::Increment);
        assert!(instance.update(&mut renderer, &mut clipboard::Null));
        assert_eq!(layouts.get(), 1);
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        assert_eq!(layouts.get(), 2);

        // A tap on the button: the events reuse the layout, the message it
        // produces asks for a new one.
        instance.queue_event(Event::Touch(touch::Event::FingerPressed {
            id,
            position: Point::new(2.0, 2.0),
        }));
        instance.queue_event(Event::Touch(touch::Event::FingerLifted {
            id,
            position: Point::new(2.0, 2.0),
        }));
        assert!(instance.update(&mut renderer, &mut clipboard::Null));
        assert_eq!(layouts.get(), 2);
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        assert_eq!(layouts.get(), 3);

        // So does changing the program from the main loop...
        let _ = instance.program_mut();
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        assert_eq!(layouts.get(), 4);

        // ...and a new viewport size.
        instance.resize(Size::new(320.0, 240.0));
        instance.redraw(Instant::ZERO, &mut renderer, &mut clipboard::Null);
        assert_eq!(layouts.get(), 5);
    }
}
