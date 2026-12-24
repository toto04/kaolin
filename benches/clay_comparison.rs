//! Compares Kaolin with Clay, both in terms of memory and of time.
//!
//! ```sh
//! cargo bench                  # everything
//! cargo bench -- menu nested   # only some scenarios
//! ```
//!
//! See `docs/BENCHMARKS.md` for how to read the results.

mod support;

use ::kaolin::{kaolin::Capacity, utils::floats::Float};
use std::{
    cell::Cell,
    hint::black_box,
    rc::Rc,
    time::{Duration, Instant},
};
use support::{Scenario, alloc::heap_usage, clay, clay::Limits, kaolin, measure, scenarios};

/// Median time taken by the function, in nanoseconds.
fn time(mut f: impl FnMut()) -> f64 {
    const SAMPLES: usize = 41;
    const SAMPLE_TIME: Duration = Duration::from_millis(10);

    // warm up, and find out how many iterations are needed for a sample
    let start = Instant::now();
    let mut iterations = 0u32;
    while start.elapsed() < SAMPLE_TIME * 5 {
        f();
        iterations += 1;
    }
    let iterations = (iterations / 5).max(1);

    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..iterations {
                f();
            }
            start.elapsed().as_nanos() as f64 / f64::from(iterations)
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    samples[SAMPLES / 2]
}

/// A measuring function which keeps track of how many bytes of text it was given.
fn counting_measure() -> (Rc<Cell<usize>>, impl Fn(&str) -> (Float, Float) + 'static) {
    let count = Rc::new(Cell::new(0));
    let counter = count.clone();
    (count, move |text: &str| {
        counter.set(counter.get() + text.len());
        measure(text)
    })
}

struct Results {
    /// Most heap memory used at any time, from the creation of the instance
    peak: usize,
    /// Heap memory used by the instance between a frame and the next
    retained: isize,
    /// Allocations made by each frame, after the first ones
    allocations: usize,
    /// Bytes of text measured by each frame, after the first ones
    measured: usize,
    /// Nanoseconds taken by each frame, after the first ones
    time: f64,
}

fn bench_kaolin(scenario: &Scenario, reserved: Option<Capacity>) -> Results {
    let (instance, usage) = heap_usage(|| {
        let instance = kaolin::new(scenario, measure);
        if let Some(capacity) = reserved {
            instance.reserve(capacity);
        }
        kaolin::draw(&instance, scenario).iter().for_each(drop);
        instance
    });
    let frame = || {
        for command in &kaolin::draw(&instance, scenario) {
            black_box(command);
        }
    };
    let ((), frame_usage) = heap_usage(frame);
    let time = time(frame);

    let (count, measure) = counting_measure();
    let instance = kaolin::new(scenario, measure);
    drop(kaolin::draw(&instance, scenario));
    count.set(0);
    kaolin::draw(&instance, scenario).iter().for_each(drop);

    Results {
        peak: usage.peak,
        retained: usage.retained,
        allocations: frame_usage.allocations,
        measured: count.get(),
        time,
    }
}

fn bench_clay(scenario: &Scenario, limits: Limits) -> Results {
    let (mut instance, usage) = heap_usage(|| {
        let mut instance = clay::new(scenario, limits, measure);
        clay::draw(&mut instance, scenario, |_| ());
        instance
    });
    let mut frame = || {
        clay::draw(&mut instance, scenario, |command| {
            black_box(command);
        })
    };
    let ((), frame_usage) = heap_usage(&mut frame);
    let time = time(frame);
    drop(instance);

    let (count, measure) = counting_measure();
    let mut instance = clay::new(scenario, limits, measure);
    clay::draw(&mut instance, scenario, |_| ());
    count.set(0);
    clay::draw(&mut instance, scenario, |_| ());

    Results {
        peak: usage.peak,
        retained: usage.retained,
        allocations: frame_usage.allocations,
        measured: count.get(),
        time,
    }
}

fn main() {
    // cargo passes some flags on its own (e.g. `--bench`)
    let filters: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .collect();

    println!(
        "| scenario | nodes | library | peak heap (B) | retained heap (B) | allocs/frame | text measured/frame (B) | time/frame (µs) |"
    );
    println!("|---|--:|---|--:|--:|--:|--:|--:|");
    for scenario in scenarios::all() {
        if !filters.is_empty() && !filters.iter().any(|f| scenario.name.contains(f.as_str())) {
            continue;
        }
        let command_count = kaolin::commands(&scenario, measure).len();
        let minimum = Limits::minimum_for(&scenario, command_count);
        let reserved = Capacity {
            nodes: scenario.node_count() + 1,
            // one more command than the elements means that some text was split. There can't be
            // more lines than commands
            lines: if command_count > scenario.node_count() {
                command_count
            } else {
                0
            },
            text_bytes: 0,
        };
        for (library, results) in [
            ("Kaolin (reserved)", bench_kaolin(&scenario, Some(reserved))),
            ("Kaolin", bench_kaolin(&scenario, None)),
            ("Clay (minimum)", bench_clay(&scenario, minimum)),
            ("Clay (default)", bench_clay(&scenario, Limits::DEFAULT)),
        ] {
            println!(
                "| {} | {} | {library} | {} | {} | {} | {} | {:.2} |",
                scenario.name,
                scenario.node_count(),
                results.peak,
                results.retained,
                results.allocations,
                results.measured,
                results.time / 1000.0,
            );
        }
    }
}
