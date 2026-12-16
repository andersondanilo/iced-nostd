//! Listen to keyboard events.
use crate::MaybeSend;
use crate::core::event;
use crate::core::keyboard::{Event, Key, Modifiers};
use crate::subscription::{self, Subscription};

/// Returns a [`Subscription`] to all the keyboard events that were not
/// captured by any widget.
pub fn listen() -> Subscription<Event> {
    #[derive(Hash)]
    struct Keyboard;

    subscription::filter_map(Keyboard, |event, status| match (event, status) {
        (crate::core::Event::Keyboard(event), event::Status::Ignored) => {
            Some(event)
        }
        _ => None,
    })
}

/// Listens to keyboard key presses not captured by any widget and calls
/// the given function to map them into messages.
pub fn on_key_press<Message>(
    f: fn(Key, Modifiers) -> Option<Message>,
) -> Subscription<Message>
where
    Message: MaybeSend + 'static,
{
    #[derive(Hash)]
    struct OnKeyPress;

    subscription::filter_map((OnKeyPress, f as usize), move |event, status| {
        match (event, status) {
            (
                crate::core::Event::Keyboard(Event::KeyPressed {
                    key,
                    modifiers,
                    ..
                }),
                event::Status::Ignored,
            ) => f(key, modifiers),
            _ => None,
        }
    })
}

/// Listens to keyboard key releases not captured by any widget and calls
/// the given function to map them into messages.
pub fn on_key_release<Message>(
    f: fn(Key, Modifiers) -> Option<Message>,
) -> Subscription<Message>
where
    Message: MaybeSend + 'static,
{
    #[derive(Hash)]
    struct OnKeyRelease;

    subscription::filter_map(
        (OnKeyRelease, f as usize),
        move |event, status| match (event, status) {
            (
                crate::core::Event::Keyboard(Event::KeyReleased {
                    key,
                    modifiers,
                    ..
                }),
                event::Status::Ignored,
            ) => f(key, modifiers),
            _ => None,
        },
    )
}
