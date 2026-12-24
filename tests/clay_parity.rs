//! Checks that Kaolin computes the same layouts as Clay, for what is supported by both.

use ::kaolin::utils::floats::Float;

#[path = "../benches/support/mod.rs"]
mod support;

use support::{
    Align, Command, Element, Flex, Scenario, Size, clay, kaolin, measure, measure_without_spaces,
    scenarios,
};

/// Both stop distributing the width when there's less than this left
const TOLERANCE: Float = 0.01;

fn matches(a: &Command, b: &Command) -> bool {
    let close = |a: Float, b: Float| (a - b).abs() <= TOLERANCE;
    match (a, b) {
        (
            Command::Rectangle {
                x,
                y,
                width,
                height,
            },
            Command::Rectangle {
                x: other_x,
                y: other_y,
                width: other_width,
                height: other_height,
            },
        ) => {
            close(*x, *other_x)
                && close(*y, *other_y)
                && close(*width, *other_width)
                && close(*height, *other_height)
        }
        (
            Command::Text { x, y, text },
            Command::Text {
                x: other_x,
                y: other_y,
                text: other_text,
            },
        ) => close(*x, *other_x) && close(*y, *other_y) && text == other_text,
        _ => false,
    }
}

fn assert_parity(scenario: &Scenario, measure: fn(&str) -> (Float, Float)) {
    let kaolin = kaolin::commands(scenario, measure);
    let clay = clay::commands(scenario, measure);
    let name = scenario.name;
    for (i, (kaolin, clay)) in kaolin.iter().zip(&clay).enumerate() {
        assert!(
            matches(kaolin, clay),
            "{name}: command {i} is different\n kaolin: {kaolin:?}\n   clay: {clay:?}"
        );
    }
    assert_eq!(kaolin.len(), clay.len(), "{name}: number of commands");
}

const CONTAINER: Flex = Flex {
    width: Size::Grow,
    height: Size::Grow,
    vertical: false,
    main: Align::Start,
    cross: Align::Start,
    gap: 3,
    padding: 5,
};

/// Every combination of direction, alignments and sizes for a container and its children
fn combinations() -> Vec<Scenario> {
    let sizes = [Size::Fit, Size::Grow, Size::Fixed(40.0)];
    let alignments = [Align::Start, Align::Center, Align::End];
    let mut scenarios = Vec::new();
    for vertical in [false, true] {
        for main in alignments {
            for cross in alignments {
                for width in sizes {
                    for height in sizes {
                        let child = |width, height| {
                            let style = Flex {
                                width,
                                height,
                                ..CONTAINER
                            };
                            Element::Flex(style, vec![Element::Text("abc".into())])
                        };
                        let container = Flex {
                            vertical,
                            main,
                            cross,
                            ..CONTAINER
                        };
                        let children = vec![
                            child(width, height),
                            child(height, width),
                            child(width, width),
                        ];
                        scenarios.push(Scenario {
                            name: "combinations",
                            window: (300, 200),
                            elements: vec![Element::Flex(container, children)],
                        });
                    }
                }
            }
        }
    }
    scenarios
}

/// Text in containers of any width, with and without newlines
fn wrapping_widths() -> Vec<Scenario> {
    let text = "The quick brown fox jumps over the lazy dog\nThen it takes a nap";
    (30..300)
        .map(|width| Scenario {
            name: "wrapping widths",
            window: (320, 240),
            elements: vec![Element::Flex(
                Flex {
                    width: Size::Fixed(width as Float),
                    height: Size::Fit,
                    padding: 0,
                    ..CONTAINER
                },
                vec![Element::Text(text.into())],
            )],
        })
        .collect()
}

/// Children with contents of different sizes that have to grow together
fn growing_contents() -> Vec<Scenario> {
    let mut scenarios = Vec::new();
    for vertical in [false, true] {
        for seed in 0..500 {
            // sizes that are neither sorted nor whole numbers
            let sizes =
                (0..2 + seed % 5).map(|i| ((seed + 1) * (i + 3) * 37 % 101) as Float * 0.73);
            let child = |size| {
                let content = Flex {
                    width: Size::Fixed(size),
                    height: Size::Fixed(size),
                    padding: 0,
                    ..CONTAINER
                };
                Element::Flex(CONTAINER, vec![Element::Flex(content, vec![])])
            };
            let container = Flex {
                vertical,
                ..CONTAINER
            };
            scenarios.push(Scenario {
                name: "growing contents",
                window: (600, 600),
                elements: vec![Element::Flex(container, sizes.map(child).collect())],
            });
        }
    }
    scenarios
}

/// Clay counts the space after a word when checking if it fits on the line, Kaolin doesn't.
fn assert_trailing_spaces_differ() {
    let scenario = Scenario {
        name: "trailing spaces",
        window: (320, 240),
        elements: vec![Element::Flex(
            Flex {
                width: Size::Fixed(42.0), // exactly 7 characters
                padding: 0,
                ..CONTAINER
            },
            vec![Element::Text("one two three".into())],
        )],
    };
    let lines = |commands: Vec<Command>| -> Vec<String> {
        commands
            .into_iter()
            .filter_map(|command| match command {
                Command::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        lines(kaolin::commands(&scenario, measure)),
        ["one two", "three"]
    );
    assert_eq!(
        lines(clay::commands(&scenario, measure)),
        ["one", "two", "three"]
    );
}

/// Clay containers can't be smaller than their content, Kaolin ones can.
fn assert_minimum_sizes_differ() {
    let fixed = || {
        let style = Flex {
            width: Size::Fixed(80.0),
            ..CONTAINER
        };
        Element::Flex(style, vec![])
    };
    let fit = Flex {
        width: Size::Fit,
        padding: 0,
        ..CONTAINER
    };
    let scenario = Scenario {
        name: "minimum sizes",
        window: (100, 100),
        elements: vec![Element::Flex(fit, vec![fixed()]), fixed()],
    };
    let first_width = |commands: Vec<Command>| match commands[0] {
        Command::Rectangle { width, .. } => width,
        _ => unreachable!(),
    };
    assert_eq!(first_width(kaolin::commands(&scenario, measure)), 20.0);
    assert_eq!(first_width(clay::commands(&scenario, measure)), 80.0);
}

/// Clay relies on global state, so everything has to be in a single test.
#[test]
fn same_layouts_as_clay() {
    for scenario in scenarios::all() {
        assert_parity(&scenario, measure_without_spaces);
        if !["wrapping", "paragraph"].contains(&scenario.name) {
            assert_parity(&scenario, measure);
        }
    }
    for scenario in combinations() {
        assert_parity(&scenario, measure);
    }
    for scenario in growing_contents() {
        assert_parity(&scenario, measure);
    }
    for scenario in wrapping_widths() {
        assert_parity(&scenario, measure_without_spaces);
    }
    assert_trailing_spaces_differ();
    assert_minimum_sizes_differ();
}
