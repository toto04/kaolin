use kaolin::{
    Kaolin,
    commands::RenderCommand,
    elements::KaolinElement,
    fixed,
    style::{DefaultColors, FlexStyle, TextStyle, border::Border, sizing::SizingDimensions},
    utils::floats::Float,
};

use std::num::NonZeroU8;

mod common;
use common::*;

/// Tests basic color inheritance from parent to child text elements.
/// Verifies that child elements inherit the color property from their parent when no explicit color is set.
#[test]
fn basic_color_inheritance() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.text("Hello, Kaolin!", TextStyle::new())
        })
    });
    let mut commands = commands.iter();

    assert_color!(commands.nth(1), TestColor::Red);
}

/// Tests color inheritance through multiple levels of nesting.
/// Ensures that color inheritance works correctly through deeply nested container structures.
#[test]
fn multi_level_color_inheritance() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.styled(FlexStyle::new(), |k| {
                // No color set, should inherit
                k.styled(FlexStyle::new(), |k| {
                    // Another level of nesting
                    k.text("Deeply Nested", TextStyle::new())
                })
            })
        })
    });
    let mut commands = commands.iter();

    // Skip containers and check text color
    commands.next(); // Outer container
    commands.next(); // Middle container  
    commands.next(); // Inner container
    assert_color!(commands.next(), TestColor::Red); // Text should inherit red
}

/// Tests color inheritance override at intermediate levels.
/// Verifies that a child container can override inherited color and pass its own color down.
#[test]
fn color_inheritance_override() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.text("Red Text", TextStyle::new())
                .styled(FlexStyle::new().color(TestColor::Black), |k| {
                    k.text("Black Text", TextStyle::new())
                })
        })
    });
    let mut commands = commands.iter();

    commands.next(); // Container
    assert_color!(commands.next(), TestColor::Red); // First text should be red
    commands.next(); // Inner container
    assert_color!(commands.next(), TestColor::Black); // Second text should be black
}

/// Tests explicit text color overriding inherited color.
/// Ensures that when a text element has an explicit color, it's not overridden by inheritance.
#[test]
fn explicit_text_color_override() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.text("Inherited Red", TextStyle::new())
                .text("Explicit Black", TextStyle::new().color(TestColor::Black))
        })
    });
    let mut commands = commands.iter();

    commands.next(); // Container
    assert_color!(commands.next(), TestColor::Red); // Should inherit red
    assert_color!(commands.next(), TestColor::Black); // Should use explicit black
}

/// Tests color inheritance with multiple siblings.
/// Verifies that all siblings inherit the same color from their parent.
#[test]
fn color_inheritance_multiple_siblings() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.text("First", TextStyle::new())
                .text("Second", TextStyle::new())
                .text("Third", TextStyle::new())
        })
    });
    let mut commands = commands.iter();

    commands.next(); // Container
    assert_color!(commands.next(), TestColor::Red); // First text
    assert_color!(commands.next(), TestColor::Red); // Second text
    assert_color!(commands.next(), TestColor::Red); // Third text
}

/// Tests default color behavior when no color is specified anywhere.
/// Ensures that default foreground color is used when no color inheritance is available.
#[test]
fn default_color_behavior() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new(), |k| {
            // No color specified
            k.text("Default Color", TextStyle::new())
        })
    });
    let mut commands = commands.iter();

    commands.next(); // Container
    assert_color!(commands.next(), TestColor::Black); // Should use default black
}

/// Tests color inheritance in complex nested structures with mixed color settings.
/// Verifies inheritance behavior in realistic complex layouts.
#[test]
fn complex_color_inheritance_scenario() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(FlexStyle::new().color(TestColor::Red), |k| {
            k.text("Red Header", TextStyle::new())
                .styled(FlexStyle::new(), |k| {
                    // Inherits red
                    k.text("Red Body", TextStyle::new())
                        .styled(FlexStyle::new().color(TestColor::Black), |k| {
                            k.text("Black Footer", TextStyle::new())
                        })
                })
        })
    });
    let mut commands = commands.iter();

    commands.next(); // Outer container
    assert_color!(commands.next(), TestColor::Red); // Header
    commands.next(); // Middle container
    assert_color!(commands.next(), TestColor::Red); // Body (inherited)
    commands.next(); // Inner container
    assert_color!(commands.next(), TestColor::Black); // Footer (overridden)
}

/// An element that only tells the renderer which color to use.
struct Icon;

impl KaolinElement<TestColor, TestColor> for Icon {
    fn get_sizing_dimensions(&self) -> (SizingDimensions, SizingDimensions) {
        (fixed!(10.0).into(), fixed!(10.0).into())
    }

    fn render(
        &self,
        (x, y): (Float, Float),
        (width, height): (Float, Float),
        _index: usize,
        inherited_color: TestColor,
    ) -> RenderCommand<'_, TestColor, TestColor> {
        RenderCommand::Custom {
            x,
            y,
            width,
            height,
            data: inherited_color,
        }
    }
}

/// Tests that custom elements know the color they should inherit.
/// Verifies the default color, a color set by an ancestor, and that siblings are not affected.
#[test]
fn custom_elements_inherit_color() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw(|k| {
        k.with_element(&Icon)
            .styled(FlexStyle::new().color(TestColor::Red), |k| {
                k.styled(FlexStyle::new(), |k| k.with_element(&Icon))
            })
            .with_element(&Icon)
    });
    let colors: Vec<TestColor> = commands
        .iter()
        .filter_map(|command| match command {
            RenderCommand::Custom { data, .. } => Some(data),
            _ => None,
        })
        .collect();
    assert_eq!(colors, [TestColor::Black, TestColor::Red, TestColor::Black]);
}

/// Tests where the default colors are used: background, border and text.
/// Unlike text, borders don't inherit the color of their container.
#[test]
fn default_colors() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let border = Border::new().width(1.0);
    let commands = kaolin.draw::<()>(|k| {
        k.text("Outside", TextStyle::new())
            .styled(FlexStyle::new().color(TestColor::Red), |k| {
                k.styled(FlexStyle::new().border(border), |k| k)
            })
    });
    let mut commands = commands.iter();

    assert_color!(commands.next(), COLORS.foreground);
    assert_color!(commands.next(), COLORS.background);
    let Some(RenderCommand::DrawRectangle { color, border, .. }) = commands.next() else {
        panic!("Expected DrawRectangle command");
    };
    assert_eq!(color, COLORS.background);
    assert_eq!(border.color, COLORS.foreground);
}

/// Tests that a color doesn't have to implement anything from Kaolin, nor `Default`.
/// This is what makes it possible to use the colors of another crate.
#[test]
fn colors_from_other_crates() {
    let [foreground, background, red] = [1, 2, 3].map(|color| NonZeroU8::new(color).unwrap());
    let colors = DefaultColors {
        foreground,
        background,
    };
    let kaolin = Kaolin::new(
        (800, 600),
        colors,
        |text: &str, _: &TextStyle<NonZeroU8>| (text.len() as Float * 10.0, 20.0),
    );
    let commands = kaolin.draw::<()>(|k| {
        k.text("Default", TextStyle::new())
            .styled(FlexStyle::new().color(red), |k| {
                k.text("Red", TextStyle::new())
            })
    });
    let colors: Vec<NonZeroU8> = commands
        .iter()
        .map(|command| match command {
            RenderCommand::DrawRectangle { color, .. } | RenderCommand::DrawText { color, .. } => {
                color
            }
            RenderCommand::Custom { .. } => unreachable!("there are no custom elements"),
        })
        .collect();
    assert_eq!(colors, [foreground, background, red]);
}
