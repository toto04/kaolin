use super::{Align, Element, Flex, Scenario, Size};

const LOREM: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod \
    tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud \
    exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.";

const ROW: Flex = Flex {
    width: Size::Fit,
    height: Size::Fit,
    vertical: false,
    main: Align::Start,
    cross: Align::Start,
    gap: 0,
    padding: 0,
};

const COLUMN: Flex = Flex {
    vertical: true,
    ..ROW
};

fn text(content: impl Into<String>) -> Element {
    Element::Text(content.into())
}

fn flex(flex: Flex, children: impl Into<Vec<Element>>) -> Element {
    Element::Flex(flex, children.into())
}

pub fn all() -> Vec<Scenario> {
    vec![
        label(),
        dashboard(),
        menu(),
        wrapping(),
        paragraph(),
        nested(),
        table(),
    ]
}

/// The smallest useful thing: some text in the middle of a tiny OLED display
fn label() -> Scenario {
    Scenario {
        name: "label",
        window: (128, 64),
        elements: vec![flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                main: Align::Center,
                cross: Align::Center,
                gap: 2,
                ..COLUMN
            },
            [text("Hello, World!"), text("Kaolin")],
        )],
    }
}

/// A typical screen of an embedded device: header, some values, footer
fn dashboard() -> Scenario {
    let value = |name: &str, value: &str| {
        flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                main: Align::Center,
                cross: Align::Center,
                padding: 4,
                gap: 2,
                ..COLUMN
            },
            [text(name), text(value)],
        )
    };
    let values = Flex {
        width: Size::Grow,
        height: Size::Grow,
        gap: 4,
        ..ROW
    };
    let bar = Flex {
        width: Size::Grow,
        cross: Align::Center,
        padding: 3,
        gap: 4,
        ..ROW
    };
    let spacer = || {
        flex(
            Flex {
                width: Size::Grow,
                ..ROW
            },
            [],
        )
    };
    Scenario {
        name: "dashboard",
        window: (320, 240),
        elements: vec![flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                gap: 4,
                padding: 4,
                ..COLUMN
            },
            [
                flex(bar, [text("Living room"), spacer(), text("12:34")]),
                flex(
                    values,
                    [value("Temperature", "21.5 C"), value("Humidity", "48 %")],
                ),
                flex(
                    values,
                    [value("Pressure", "1013 hPa"), value("CO2", "612 ppm")],
                ),
                flex(bar, [text("WiFi ok"), spacer(), text("87 %")]),
            ],
        )],
    }
}

/// A list of items with an icon and a description
fn menu() -> Scenario {
    let item = |i: usize| {
        flex(
            Flex {
                width: Size::Grow,
                cross: Align::Center,
                padding: 2,
                gap: 6,
                ..ROW
            },
            [
                flex(
                    Flex {
                        width: Size::Fixed(12.0),
                        height: Size::Fixed(12.0),
                        ..ROW
                    },
                    [],
                ),
                text(format!("Menu item number {i}")),
            ],
        )
    };
    Scenario {
        name: "menu",
        window: (240, 400),
        elements: vec![flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                padding: 4,
                gap: 2,
                ..COLUMN
            },
            (0..20).map(item).collect::<Vec<_>>(),
        )],
    }
}

/// Short texts competing for space, some of which need to wrap
fn wrapping() -> Scenario {
    const TEXT: &str = "This is a long text that should wrap";
    let grow = Flex {
        width: Size::Grow,
        height: Size::Grow,
        ..ROW
    };
    let centered = Flex {
        main: Align::Center,
        cross: Align::Center,
        padding: 2,
        ..grow
    };
    Scenario {
        name: "wrapping",
        window: (800, 600),
        elements: vec![
            flex(
                Flex {
                    width: Size::Fixed(100.0),
                    ..ROW
                },
                [text(TEXT)],
            ),
            flex(grow, [text(TEXT)]),
            flex(grow, [text(TEXT)]),
            flex(
                Flex {
                    padding: 16,
                    ..grow
                },
                [
                    flex(
                        Flex {
                            width: Size::Fixed(100.0),
                            height: Size::Fixed(100.0),
                            ..ROW
                        },
                        [],
                    ),
                    flex(centered, [text(TEXT)]),
                ],
            ),
        ],
    }
}

/// Lots of text, on lots of lines
fn paragraph() -> Scenario {
    Scenario {
        name: "paragraph",
        window: (320, 480),
        elements: vec![flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                padding: 8,
                gap: 8,
                ..COLUMN
            },
            [text(LOREM), text(LOREM), text(LOREM)],
        )],
    }
}

/// Containers inside of containers, inside of containers
fn nested() -> Scenario {
    let innermost = text("Deep");
    let element = (0..32).fold(innermost, |child, i| {
        flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                vertical: i % 2 == 0,
                padding: 1,
                gap: 1,
                ..ROW
            },
            [child, text("x")],
        )
    });
    Scenario {
        name: "nested",
        window: (480, 480),
        elements: vec![element],
    }
}

/// Way bigger than anything that would fit on a display, to see how things scale
fn table() -> Scenario {
    let row = |i: usize| {
        let cell = |j: usize| {
            flex(
                Flex {
                    width: Size::Grow,
                    padding: 2,
                    ..ROW
                },
                [text(format!("{i}:{j}"))],
            )
        };
        flex(
            Flex {
                width: Size::Grow,
                gap: 2,
                ..ROW
            },
            (0..5).map(cell).collect::<Vec<_>>(),
        )
    };
    Scenario {
        name: "table",
        window: (800, 7200),
        elements: vec![flex(
            Flex {
                width: Size::Grow,
                height: Size::Grow,
                ..COLUMN
            },
            (0..500).map(row).collect::<Vec<_>>(),
        )],
    }
}
