//! Tasks and subscriptions run by `Instance`, without an executor.
use iced_runtime::core::clipboard;
use iced_runtime::core::keyboard::{self, Key};
use iced_runtime::core::time::{self, Duration, Instant};
use iced_runtime::core::{Element, Event, Size};
use iced_runtime::futures::futures::stream;
use iced_runtime::futures::{self, Subscription};
use iced_runtime::task::Handle;
use iced_runtime::widget::operation;
use iced_runtime::{Instance, Program, Task};
use iced_widget::{Theme, column, text_input};

use std::cell::{Cell, RefCell};
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

#[derive(Debug, Clone, PartialEq)]
enum Message {
    /// Runs the task in `App::next_task`.
    Start,
    Got(u32),
    Typed(String),
    Focused(bool),
    Tick(Instant),
    Key(String),
}

#[derive(Default)]
struct App {
    log: Vec<Message>,
    next_task: RefCell<Option<Task<Message>>>,
    /// Whether to subscribe to `ticks` and `keys`.
    ticks: Option<Duration>,
    keys: bool,
    counter: bool,
    value: String,
}

impl Program for App {
    type Message = Message;
    type Theme = Theme;
    type Renderer = ();

    fn update(&mut self, message: Message) -> Task<Message> {
        self.log.push(message.clone());

        match message {
            Message::Start => {
                self.next_task.borrow_mut().take().unwrap_or_default()
            }
            Message::Typed(value) => {
                self.value = value;
                Task::none()
            }
            _ => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message, Theme, ()> {
        column![
            text_input("first", &self.value)
                .id("first")
                .on_input(Message::Typed),
            text_input("second", "")
                .id("second")
                .on_input(Message::Typed),
        ]
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            self.ticks
                .map(|every| futures::time::every(every).map(Message::Tick))
                .unwrap_or_default(),
            if self.keys {
                futures::keyboard::on_key_press(|key, _| match key {
                    Key::Character(c) => Some(Message::Key(c.to_string())),
                    _ => None,
                })
            } else {
                Subscription::none()
            },
            if self.counter {
                Subscription::run(counter).map(Message::Got)
            } else {
                Subscription::none()
            },
        ])
    }
}

/// Counts 1, 2, 3... one value per poll.
fn counter() -> impl futures::Stream<Item = u32> {
    stream::unfold(0, |n| async move { Some((n + 1, n + 1)) })
}

struct Harness {
    instance: Instance<App>,
}

impl Harness {
    fn new(app: App) -> Self {
        Self {
            instance: Instance::new(app, Size::new(200.0, 100.0)),
        }
    }

    fn update(&mut self) -> bool {
        self.instance.update(&mut (), &mut clipboard::Null)
    }

    fn start(&mut self, task: Task<Message>) {
        *self.instance.program().next_task.borrow_mut() = Some(task);
        self.instance.publish(Message::Start);
        let _ = self.update();
    }

    /// The messages after `Start`.
    fn log(&self) -> Vec<Message> {
        self.instance
            .program()
            .log
            .iter()
            .filter(|message| **message != Message::Start)
            .cloned()
            .collect()
    }
}

/// A future that is pending for `polls` polls.
struct Pending {
    polls: Rc<Cell<u32>>,
    remaining: u32,
}

impl Future for Pending {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        self.polls.set(self.polls.get() + 1);

        if self.remaining == 0 {
            Poll::Ready(self.polls.get())
        } else {
            self.remaining -= 1;
            Poll::Pending
        }
    }
}

#[test]
fn done_resolves_in_the_same_update() {
    let mut h = Harness::new(App::default());

    h.start(Task::done(Message::Got(7)));
    assert_eq!(h.log(), [Message::Got(7)]);
    assert!(!h.instance.has_pending_tasks());
}

#[test]
fn pending_futures_are_polled_on_every_update() {
    let mut h = Harness::new(App::default());
    let polls = Rc::new(Cell::new(0));

    h.start(Task::perform(
        Pending {
            polls: polls.clone(),
            remaining: 2,
        },
        Message::Got,
    ));
    assert_eq!(h.log(), []);
    assert!(h.instance.has_pending_tasks());

    assert!(!h.update());
    assert!(h.update(), "the third poll resolves");
    assert_eq!(h.log(), [Message::Got(3)]);
    assert!(!h.instance.has_pending_tasks());
}

#[test]
fn combinators_keep_their_order() {
    let mut h = Harness::new(App::default());

    h.start(
        Task::done(1)
            .chain(Task::done(2))
            .then(|n| Task::batch([Task::done(n * 10), Task::done(n * 10 + 1)]))
            .map(Message::Got),
    );
    assert_eq!(
        h.log(),
        [
            Message::Got(10),
            Message::Got(11),
            Message::Got(20),
            Message::Got(21),
        ]
    );

    let mut h = Harness::new(App::default());

    h.start(
        Task::batch([Task::done(1), Task::done(2), Task::done(3)])
            .collect()
            .map(|all| Message::Got(all.iter().sum())),
    );
    assert_eq!(h.log(), [Message::Got(6)]);
}

#[test]
fn aborted_tasks_produce_nothing() {
    let mut h = Harness::new(App::default());
    let polls = Rc::new(Cell::new(0));
    let pending = |polls: &Rc<Cell<u32>>| {
        Task::perform(
            Pending {
                polls: polls.clone(),
                remaining: 1,
            },
            Message::Got,
        )
    };

    let (task, handle) = pending(&polls).abortable();
    h.start(task);
    handle.abort();
    assert!(handle.is_aborted());
    let _ = h.update();
    let _ = h.update();
    assert_eq!(h.log(), []);
    assert!(!h.instance.has_pending_tasks());

    // Dropping an `abort_on_drop` handle aborts too.
    let (task, handle): (_, Handle) = pending(&polls).abortable();
    let handle = handle.abort_on_drop();
    h.start(task);
    drop(handle);
    let _ = h.update();
    assert_eq!(h.log(), []);
}

#[test]
fn widget_operations_focus_and_query() {
    let mut h = Harness::new(App::default());

    h.start(operation::focus("second"));
    h.start(operation::is_focused("second").map(Message::Focused));
    h.start(operation::is_focused("first").map(Message::Focused));
    assert_eq!(h.log(), [Message::Focused(true), Message::Focused(false)]);

    // Focus moves with `focus_previous`.
    h.start(operation::focus_previous());
    h.start(operation::is_focused("first").map(Message::Focused));
    assert_eq!(h.log().last(), Some(&Message::Focused(true)));
}

/// The only test that moves the frame clock: it is global, and tests run in
/// parallel.
#[test]
fn every_ticks_with_the_frame_clock() {
    // With `iced_core/std`, time comes from the OS and cannot be steered.
    time::set_now(Instant::from_micros(1));
    if Instant::now() != Instant::from_micros(1) {
        return;
    }

    time::set_now(Instant::ZERO);

    let mut h = Harness::new(App {
        ticks: Some(Duration::from_secs(1)),
        ..App::default()
    });

    // The first poll arms the timer.
    let _ = h.update();
    assert_eq!(
        h.instance.next_wakeup(),
        Some(Instant::ZERO),
        "the first frame is still to be drawn"
    );

    time::set_now(Instant::from_micros(999_999));
    assert!(!h.update());

    time::set_now(Instant::from_micros(1_000_000));
    assert!(h.update());
    assert_eq!(h.log(), [Message::Tick(Instant::from_micros(1_000_000))]);

    // Missed intervals are skipped, not produced in a burst.
    time::set_now(Instant::from_micros(3_500_000));
    assert!(h.update());
    assert_eq!(h.log().len(), 2);

    let mut renderer = ();
    h.instance.redraw(
        Instant::from_micros(3_500_000),
        &mut renderer,
        &mut clipboard::Null,
    );
    assert_eq!(
        h.instance.next_wakeup(),
        Some(Instant::from_micros(4_000_000)),
        "the next tick, once nothing else is pending"
    );
}

#[test]
fn event_subscriptions_receive_queued_events() {
    let mut h = Harness::new(App {
        keys: true,
        ..App::default()
    });

    h.instance
        .queue_event(Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character("a".into()),
            modified_key: Key::Character("a".into()),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: Some("a".into()),
            repeat: false,
        }));
    assert!(h.update());
    assert_eq!(h.log(), [Message::Key("a".to_owned())]);
}

#[test]
fn subscriptions_keep_running_while_returned() {
    let mut h = Harness::new(App {
        counter: true,
        ..App::default()
    });

    // The counter produces at most 16 values per poll; it keeps counting
    // across updates instead of starting over.
    let _ = h.update();
    let first = h.log().len();
    let _ = h.update();
    let got: Vec<_> = h
        .log()
        .into_iter()
        .filter_map(|message| match message {
            Message::Got(n) => Some(n),
            _ => None,
        })
        .collect();

    assert!(first > 0);
    assert_eq!(got, (1..=got.len() as u32).collect::<Vec<_>>());

    // Removing it stops it.
    h.instance.program_mut().counter = false;
    h.instance.publish(Message::Start);
    let _ = h.update();
    let count = h.log().len();
    let _ = h.update();
    assert_eq!(h.log().len(), count);
}

#[test]
fn poll_reports_work_for_async_main_loops() {
    let mut h = Harness::new(App::default());
    let polls = Rc::new(Cell::new(0));
    let mut context = Context::from_waker(std::task::Waker::noop());

    h.start(Task::perform(
        Pending {
            polls: polls.clone(),
            remaining: 1,
        },
        Message::Got,
    ));
    assert_eq!(h.instance.poll(&mut context), Poll::Ready(()));
    assert_eq!(h.log(), [], "`poll` only queues the message");
    assert!(h.update());
    assert_eq!(h.log(), [Message::Got(2)]);
    assert_eq!(h.instance.poll(&mut context), Poll::Pending);
}
