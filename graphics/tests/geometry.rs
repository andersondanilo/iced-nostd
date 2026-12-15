//! Basic checks of the `no_std` geometry API.
use iced_graphics::core::{Color, Point, Rectangle, Size};
use iced_graphics::geometry::path::lyon_path::Event;
use iced_graphics::geometry::{Cache, Frame, Path, Stroke};
use iced_graphics::gradient::Linear;

#[test]
fn paths_are_built_with_lyon() {
    let rectangle = Path::rectangle(Point::ORIGIN, Size::new(10.0, 5.0));
    let lines = rectangle
        .raw()
        .iter()
        .filter(|event| matches!(event, Event::Line { .. }))
        .count();

    assert_eq!(lines, 3); // the 4th side is the `close` of the `End` event

    let circle = Path::circle(Point::new(5.0, 5.0), 5.0);
    assert!(circle.raw().iter().count() > 4);
}

#[test]
fn gradient_stops_are_validated() {
    let gradient = Linear::new(Point::ORIGIN, Point::new(1.0, 0.0))
        .add_stop(0.0, Color::BLACK)
        .add_stop(1.0, Color::WHITE)
        .add_stop(2.0, Color::BLACK); // ignored: out of range

    let offsets: Vec<f32> =
        gradient.stops.iter().flatten().map(|s| s.offset).collect();

    assert_eq!(offsets, [0.0, 1.0]);
}

#[test]
fn null_renderer_supports_frames_and_caches() {
    let renderer = ();
    let cache = Cache::<()>::new();
    let mut calls = 0;

    for _ in 0..3 {
        cache.draw(
            &renderer,
            Size::new(100.0, 100.0),
            |frame: &mut Frame<()>| {
                calls += 1;
                frame.stroke(
                    &Path::line(Point::ORIGIN, Point::new(10.0, 10.0)),
                    Stroke::default().with_width(2.0),
                );
            },
        );
    }

    // The geometry is only generated once while the cache is filled
    assert_eq!(calls, 1);

    cache.clear();
    let _ = cache.draw_with_bounds(
        &renderer,
        Rectangle::with_size(Size::new(10.0, 10.0)),
        |_frame: &mut Frame<()>| calls += 1,
    );
    assert_eq!(calls, 2);
}
