//! Checks that the memory used by Kaolin is what the documentation promises.

#[path = "../benches/support/mod.rs"]
mod support;

use ::kaolin::{
    Kaolin, fixed,
    kaolin::Capacity,
    sizing,
    style::{FlexStyle, TextStyle},
};
use support::{
    alloc::{HeapUsage, heap_usage},
    kaolin::{Rgb565, draw, new},
    measure, scenarios,
};

const NOTHING: HeapUsage = HeapUsage {
    allocations: 0,
    peak: 0,
    retained: 0,
};

/// Once the buffers are big enough, drawing the same thing again doesn't need any allocation.
#[test]
fn no_allocations_after_the_first_frame() {
    for scenario in scenarios::all() {
        let kaolin = new(&scenario, measure);
        let first: usize = draw(&kaolin, &scenario).len();
        for _ in 0..3 {
            let (count, usage) = heap_usage(|| draw(&kaolin, &scenario).len());
            assert_eq!(usage, NOTHING, "{}", scenario.name);
            assert_eq!(count, first, "{}", scenario.name);
        }
    }
}

/// When the memory is reserved in advance not even the first frame allocates.
#[test]
fn no_allocations_with_reserved_memory() {
    let kaolin = Kaolin::<Rgb565>::new((200, 100), |text, _| measure(text));
    let capacity = Capacity {
        nodes: 5, // two containers, two texts, and the root
        lines: 2,
        text_bytes: 8,
    };
    let ((), usage) = heap_usage(|| kaolin.reserve(capacity));
    assert_eq!(usage.allocations, 3);
    assert_eq!(kaolin.capacity(), capacity);

    let ((), usage) = heap_usage(|| {
        let commands = kaolin.draw::<()>(|k| {
            k.styled(FlexStyle::new().sizing(sizing!(fixed!(60.0))), |k| {
                k.text("split on two lines", TextStyle::new())
            })
            .styled(FlexStyle::new(), |k| {
                k.text_fmt(format_args!("{:.1} C", 21.54), TextStyle::new())
            })
        });
        assert_eq!(commands.len(), 5);
    });
    assert_eq!(usage, NOTHING);
    assert_eq!(kaolin.capacity(), capacity);
}

/// The memory is given back even if the layout is never rendered, or if it panics halfway.
#[test]
fn memory_is_always_given_back() {
    let kaolin = Kaolin::<Rgb565>::new((200, 100), |text, _| measure(text));
    let capacity = Capacity {
        nodes: 10,
        lines: 10,
        text_bytes: 10,
    };
    kaolin.reserve(capacity);

    drop(kaolin.draw::<()>(|k| k.text("never rendered", TextStyle::new())));
    assert_eq!(kaolin.capacity(), capacity);

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        drop(kaolin.draw::<()>(|k| {
            let _k = k.text("before", TextStyle::new());
            panic!("something went wrong")
        }));
    }));
    assert!(result.is_err());
    assert_eq!(kaolin.capacity(), capacity);
}

/// It's fine to draw something while still holding on the commands of another frame.
#[test]
fn overlapping_frames() {
    let kaolin = Kaolin::<Rgb565>::new((200, 100), |text, _| measure(text));
    let first = kaolin.draw::<()>(|k| k.text_fmt(format_args!("first"), TextStyle::new()));
    let second = kaolin.draw::<()>(|k| k.text_fmt(format_args!("second"), TextStyle::new()));
    assert_eq!((first.len(), second.len()), (1, 1));
    assert!(format!("{:?}", first.iter().next()).contains("first"));
    assert!(format!("{:?}", second.iter().next()).contains("second"));
}
