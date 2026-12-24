use kaolin::{
    Kaolin,
    commands::RenderCommand,
    fixed, grow, sizing,
    style::{
        FlexStyle, TextStyle,
        layout::{Direction, Justification, Layout},
        padding::Padding,
    },
    utils::floats::Float,
};

mod common;
use common::*;

/// Tests basic gap functionality between horizontal elements.
/// Verifies that the gap property correctly spaces out child elements.
#[test]
fn basic_horizontal_gaps() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .layout(Layout::new().gap(20.0)),
            |k| {
                k.text("First", TextStyle::new()) // 50px wide
                    .text("Second", TextStyle::new()) // 60px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0));
    assert_position!(commands.next(), (0.0, 0.0)); // First text
    assert_position!(commands.next(), (70.0, 0.0)); // Second text (50 + 20 gap)
}

/// Tests gaps in vertical layout direction.
/// Ensures that gaps work correctly when elements are stacked vertically.
#[test]
fn vertical_gaps() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .layout(Layout::new().direction(Direction::TopToBottom).gap(15.0)),
            |k| {
                k.text("Top", TextStyle::new()) // 20px tall
                    .text("Middle", TextStyle::new()) // 20px tall
                    .text("Bottom", TextStyle::new()) // 20px tall
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0));
    assert_position!(commands.next(), (0.0, 0.0)); // Top text
    assert_position!(commands.next(), (0.0, 35.0)); // Middle text (20 + 15 gap)
    assert_position!(commands.next(), (0.0, 70.0)); // Bottom text (20 + 15 + 20 + 15)
}

/// Tests interaction between gaps and justification.
/// Verifies that SpaceBetween justification overrides gap when it results in larger spacing.
#[test]
fn gaps_with_space_between_justification() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .layout(
                    Layout::new()
                        .gap(10.0) // Small gap
                        .justification(Justification::SpaceBetween),
                ),
            |k| {
                k.text("Left", TextStyle::new()) // 40px wide
                    .text("Right", TextStyle::new()) // 50px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0));
    assert_position!(commands.next(), (0.0, 0.0)); // Left text
    // SpaceBetween creates larger gap than 10px: (800 - 90) = 710px between elements
    assert_position!(commands.next(), (750.0, 0.0)); // Right text
}

/// Tests gaps with space around justification.
/// Ensures that the gap is only a minimum, and it's not added to the space given by SpaceAround.
#[test]
fn gaps_with_space_around_justification() {
    let kaolin = Kaolin::new((600, 400), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(600.0), fixed!(400.0)))
                .layout(
                    Layout::new()
                        .gap(20.0)
                        .justification(Justification::SpaceAround),
                ),
            |k| {
                k.text("A", TextStyle::new()) // 10px wide
                    .text("B", TextStyle::new()) // 10px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (600.0, 400.0));
    // Total content width = 20px, available = 580px
    // SpaceAround gap = 580/2 = 290px (max of this and 20px gap), and half at the edges
    assert_position!(commands.next(), (145.0, 0.0)); // A
    assert_position!(commands.next(), (445.0, 0.0)); // B (145 + 10 + 290)
}

/// Tests large gaps that might affect layout significantly.
/// Verifies that very large gaps are handled correctly without breaking layout.
#[test]
fn large_gaps() {
    let kaolin = Kaolin::new((500, 300), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(500.0), fixed!(300.0)))
                .layout(Layout::new().gap(200.0)), // Very large gap
            |k| {
                k.text("Left", TextStyle::new()) // 40px wide
                    .text("Right", TextStyle::new()) // 50px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (500.0, 300.0));
    assert_position!(commands.next(), (0.0, 0.0)); // Left text, vertically centered
    assert_position!(commands.next(), (240.0, 0.0)); // Right text (40 + 200 gap)
}

/// Tests gaps combined with padding.
/// Ensures that gaps and padding work together correctly without interfering.
#[test]
fn gaps_with_padding() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .padding(Padding::all(30.0))
                .layout(Layout::new().gap(15.0)),
            |k| {
                k.text("First", TextStyle::new()) // 50px wide
                    .text("Second", TextStyle::new()) // 60px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0));
    // Positioning accounts for padding
    assert_position!(commands.next(), (30.0, 30.0)); // First text (padding offset)
    assert_position!(commands.next(), (95.0, 30.0)); // Second text (30 + 50 + 15 gap)
}

/// Tests gaps in mixed fixed and growable layouts.
/// Verifies that gaps are correctly maintained when elements have different sizing behaviors.
#[test]
fn gaps_with_mixed_sizing() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .layout(Layout::new().gap(25.0)),
            |k| {
                k.styled(FlexStyle::new().sizing(sizing!(fixed!(100.0))), |k| k)
                    .styled(FlexStyle::new().sizing(sizing!(grow!(1.0))), |k| k)
                    .styled(FlexStyle::new().sizing(sizing!(fixed!(150.0))), |k| k)
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0)); // Container
    assert_position!(commands.next(), (0.0, 0.0)); // Fixed 100px element
    // Growable element: total - fixed elements - gaps = 800 - 250 - 50 = 500px
    assert_multiple!(
        commands.next(),
        assert_size((500.0, 600.0)),
        assert_position((125.0, 0.0)) // 100 + 25 gap
    );
    assert_multiple!(
        commands.next(),
        assert_size((150.0, 150.0)),
        assert_position((650.0, 0.0)) // 100 + 25 + 500 + 25
    );
}

/// Tests zero gaps (should behave like no gap specified).
/// Ensures that explicitly setting gap to 0 works correctly.
#[test]
fn zero_gaps() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(800.0), fixed!(600.0)))
                .layout(Layout::new().gap(0.0)),
            |k| {
                k.text("Adjacent", TextStyle::new()) // 80px wide
                    .text("Elements", TextStyle::new()) // 80px wide
            },
        )
    });
    let mut commands = commands.iter();

    assert_size!(commands.next(), (800.0, 600.0));
    assert_position!(commands.next(), (0.0, 0.0)); // First text
    assert_position!(commands.next(), (80.0, 0.0)); // Second text (no gap)
}

/// Where children of the given sizes start, in a container of 200px with a gap between them.
fn starts(
    justification: Justification,
    direction: Direction,
    (before, after): (Float, Float),
    gap: Float,
    sizes: &[Float],
) -> Vec<Float> {
    let vertical = matches!(direction, Direction::TopToBottom);
    // the other axis has a different padding, to be sure that they are not mixed up
    let padding = if vertical {
        Padding::new(3.0, 5.0, before, after)
    } else {
        Padding::new(before, after, 3.0, 5.0)
    };
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .sizing(sizing!(fixed!(200.0)))
                .padding(padding)
                .layout(
                    Layout::new()
                        .direction(direction)
                        .justification(justification)
                        .gap(gap),
                ),
            |k| {
                sizes.iter().fold(k, |k, size| {
                    k.styled(FlexStyle::new().sizing(sizing!(fixed!(*size))), |k| k)
                })
            },
        )
    });
    commands
        .iter()
        .skip(1)
        .map(|command| match command {
            RenderCommand::DrawRectangle { x, y, .. } => {
                if vertical {
                    y
                } else {
                    x
                }
            }
            _ => unreachable!("there are only containers"),
        })
        .collect()
}

/// Tests how each justification distributes the space, in both directions.
/// Verifies that padding is excluded, even when it's not the same on both sides.
#[test]
fn space_distribution_with_padding() {
    use Justification::*;
    for direction in [Direction::LeftToRight, Direction::TopToBottom] {
        let starts = |justification, padding, sizes: &[Float]| {
            starts(justification, direction, padding, 0.0, sizes)
        };

        // 120px left without padding
        let sizes = [20.0, 40.0, 20.0];
        assert_eq!(starts(SpaceBetween, (0.0, 0.0), &sizes), [0.0, 80.0, 180.0]);
        assert_eq!(starts(SpaceAround, (0.0, 0.0), &sizes), [20.0, 80.0, 160.0]);
        assert_eq!(starts(SpaceEvenly, (0.0, 0.0), &sizes), [30.0, 80.0, 150.0]);

        // 60px left, from 10 to 150
        let padding = (10.0, 50.0);
        assert_eq!(starts(SpaceBetween, padding, &sizes), [10.0, 60.0, 130.0]);
        assert_eq!(starts(SpaceAround, padding, &sizes), [20.0, 60.0, 120.0]);
        assert_eq!(starts(SpaceEvenly, padding, &sizes), [25.0, 60.0, 115.0]);

        // a single child is at the start, or in the middle
        assert_eq!(starts(SpaceBetween, padding, &[40.0]), [10.0]);
        assert_eq!(starts(SpaceAround, padding, &[40.0]), [60.0]);
        assert_eq!(starts(SpaceEvenly, padding, &[40.0]), [60.0]);
    }
}

/// Tests what happens when there isn't enough space for the gap at the edges, or at all.
/// Children should stay inside of the container if they fit, and only overflow at the end.
#[test]
fn space_distribution_with_little_space() {
    use Justification::*;
    for direction in [Direction::LeftToRight, Direction::TopToBottom] {
        let starts = |justification, gap, sizes: &[Float]| {
            starts(justification, direction, (10.0, 10.0), gap, sizes)
        };
        for justification in [SpaceBetween, SpaceAround, SpaceEvenly] {
            // 180px, there's only enough space for the gap between the children
            assert_eq!(starts(justification, 20.0, &[80.0, 80.0]), [10.0, 110.0]);
            // too big, even without a gap
            assert_eq!(starts(justification, 20.0, &[120.0, 80.0]), [10.0, 150.0]);
        }
        // 40px left: the gap takes 30, and the edges share the rest
        assert_eq!(starts(SpaceAround, 30.0, &[70.0, 70.0]), [15.0, 115.0]);
        assert_eq!(starts(SpaceEvenly, 30.0, &[70.0, 70.0]), [15.0, 115.0]);

        // the center stays in the middle: 40px too big, 20 on each side
        assert_eq!(starts(Center, 20.0, &[120.0, 80.0]), [-10.0, 130.0]);
    }
}

/// Tests that a container which fits its content has no space to distribute.
#[test]
fn no_space_to_distribute_when_fitting() {
    use Justification::*;
    for justification in [SpaceBetween, SpaceAround, SpaceEvenly] {
        let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
        let commands = kaolin.draw::<()>(|k| {
            k.styled(
                FlexStyle::new()
                    .padding(Padding::all(5.0))
                    .layout(Layout::new().justification(justification).gap(10.0)),
                |k| k.text("A", TextStyle::new()).text("B", TextStyle::new()),
            )
        });
        let mut commands = commands.iter();

        assert_size!(commands.next(), (40.0, 30.0)); // 5 + 10 + 10 + 10 + 5
        assert_position!(commands.next(), (5.0, 5.0)); // A
        assert_position!(commands.next(), (25.0, 5.0)); // B
    }
}
