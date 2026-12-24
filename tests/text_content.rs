use kaolin::{
    Kaolin,
    commands::{RenderCommand, RenderCommands},
    elements::KaolinElement,
    fit, fixed, grow, sizing,
    style::{
        FlexStyle, TextStyle,
        layout::{Direction, Layout},
        padding::Padding,
        sizing::SizingDimensions,
    },
    utils::floats::Float,
};

mod common;
use common::*;

fn lines<'a>(commands: &'a RenderCommands<TestColor, ()>) -> Vec<(&'a str, Float)> {
    commands
        .iter()
        .filter_map(|command| match command {
            RenderCommand::DrawText { text, y, .. } => Some((text, y)),
            _ => None,
        })
        .collect()
}

/// Draws the text in a container of the given width.
/// Returns the height of the container, and the content and position of each line
fn draw_in_width(text: &str, width: Float) -> (Float, Vec<(String, Float)>) {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new().sizing(sizing!(fixed!(width), fit!())),
            |k| k.text(text, TextStyle::new()),
        )
    });
    let Some(RenderCommand::DrawRectangle { height, .. }) = commands.iter().next() else {
        panic!("the container should be the first command")
    };
    let lines = lines(&commands)
        .into_iter()
        .map(|(text, y)| (text.to_string(), y))
        .collect();
    (height, lines)
}

fn owned<const N: usize>(lines: [(&str, Float); N]) -> Vec<(String, Float)> {
    lines.map(|(text, y)| (text.to_string(), y)).into()
}

/// The text in the commands is the one that was passed by the user, not a copy of it.
#[test]
fn text_is_never_copied() {
    let content = String::from("This is a long text that should wrap");
    let original = content.as_bytes().as_ptr_range();

    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.text(&content, TextStyle::new())
            .styled(FlexStyle::new().sizing(sizing!(fixed!(100.0))), |k| {
                k.text(&content, TextStyle::new())
            })
    });

    let lines = lines(&commands);
    assert_eq!(lines.len(), 1 + 5);
    for (line, _) in lines {
        let line = line.as_bytes().as_ptr_range();
        assert!(original.start <= line.start && line.end <= original.end);
    }
}

/// Text can be created while drawing, and gets wrapped like any other.
#[test]
fn formatted_text() {
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    // more than once, to check that nothing is left from the previous frame
    for frame in 0..3 {
        let commands = kaolin.draw::<()>(|k| {
            k.styled(
                FlexStyle::new()
                    .sizing(sizing!(fixed!(80.0), fit!()))
                    .layout(Layout::new().direction(Direction::TopToBottom)),
                |k| {
                    (1..=2).fold(k, |k, i| {
                        k.text_fmt(format_args!("frame {frame} item {i}"), TextStyle::new())
                    })
                },
            )
        });
        let frame = format!("frame {frame}");
        assert_eq!(
            lines(&commands),
            [
                (frame.as_str(), 0.0),
                ("item 1", 20.0),
                (frame.as_str(), 40.0),
                ("item 2", 60.0),
            ]
        );
    }
}

/// Empty lines take space. This used to panic.
#[test]
fn empty_lines() {
    assert_eq!(
        draw_in_width("a\n\nb", 500.0),
        (60.0, owned([("a", 0.0), ("b", 40.0)]))
    );
    assert_eq!(draw_in_width("\na", 500.0), (40.0, owned([("a", 20.0)])));
    assert_eq!(draw_in_width("a\n", 500.0), (20.0, owned([("a", 0.0)])));
    assert_eq!(draw_in_width(" \n ", 500.0).1, []);
}

/// The lines before a newline need to be wrapped too, and all of them count for the height.
#[test]
fn newlines_and_wrapping() {
    assert_eq!(
        draw_in_width("aaaa bbbb\nc", 60.0),
        (60.0, owned([("aaaa", 0.0), ("bbbb", 20.0), ("c", 40.0)]))
    );
    assert_eq!(
        draw_in_width("aaa bbb\r\nccc ddd", 40.0),
        (
            80.0,
            owned([("aaa", 0.0), ("bbb", 20.0), ("ccc", 40.0), ("ddd", 60.0)])
        )
    );
}

/// Characters longer than a byte are never cut in half. Languages that don't use spaces can wrap
/// between any two ideographs.
#[test]
fn multibyte_text() {
    let (_, lines) = draw_in_width("è già l'ora 日本語 più caffè", 120.0);
    let text: String = lines.into_iter().map(|(text, _)| text).collect();
    assert_eq!(text.replace(' ', ""), "ègiàl'ora日本語piùcaffè");
}

/// When the space left can't be split because of rounding, the layout has to end anyway.
/// This used to be an infinite loop.
#[test]
fn growing_with_rounding_errors() {
    for height in [64, 128, 170, 240, 320] {
        for children in 1..10 {
            let kaolin = Kaolin::new((100, height), COLORS, measure_text);
            let commands = kaolin.draw::<()>(|k| {
                k.styled(
                    FlexStyle::new()
                        .sizing(sizing!(grow!()))
                        .padding(Padding::all(5.0))
                        .layout(Layout::new().direction(Direction::TopToBottom)),
                    |k| {
                        (0..children).fold(k, |k, i| {
                            let factor = (1 + i % 3) as Float;
                            k.styled(FlexStyle::new().sizing(sizing!(grow!(factor))), |k| k)
                        })
                    },
                )
            });
            let total: Float = commands
                .iter()
                .skip(1)
                .map(|command| match command {
                    RenderCommand::DrawRectangle { height, .. } => height,
                    _ => unreachable!(),
                })
                .sum();
            assert!((total - (height - 10) as Float).abs() < 0.01);
        }
    }
}

/// Custom elements can take part in the layout, and draw more than one thing.
#[test]
fn custom_element_with_multiple_commands() {
    struct Underlined<'a>(&'a str);

    impl KaolinElement<TestColor, ()> for Underlined<'_> {
        fn get_sizing_dimensions(&self) -> (SizingDimensions, SizingDimensions) {
            (fixed!(self.0.len() as Float * 10.0).into(), fit!().into())
        }

        fn fit_height_unbound(&self, _final_width: Float) -> Float {
            22.0
        }

        fn command_count(&self) -> usize {
            2
        }

        fn render(
            &self,
            (x, y): (Float, Float),
            (width, height): (Float, Float),
            index: usize,
            _inherited_color: TestColor,
        ) -> RenderCommand<'_, TestColor, ()> {
            match index {
                0 => RenderCommand::DrawText {
                    text: self.0,
                    x,
                    y,
                    font_id: 0,
                    font_size: 16.0,
                    color: TestColor::Black,
                },
                _ => RenderCommand::DrawRectangle {
                    x,
                    y: y + height - 2.0,
                    width,
                    height: 2.0,
                    color: TestColor::Black,
                    corner_radius: 0.0,
                    border: NO_BORDER,
                },
            }
        }
    }

    let title = Underlined("Title");
    let kaolin = Kaolin::new((800, 600), COLORS, measure_text);
    let commands = kaolin.draw::<()>(|k| {
        k.styled(
            FlexStyle::new()
                .padding(Padding::all(5.0))
                .layout(Layout::new().direction(Direction::TopToBottom)),
            |k| k.with_element(&title).text("text", TextStyle::new()),
        )
    });
    assert_eq!(commands.len(), 4);
    let mut commands = commands.iter();
    assert_size!(commands.next(), (60.0, 52.0));
    assert_multiple!(
        commands.next(),
        assert_text_content("Title"),
        assert_position((5.0, 5.0))
    );
    assert_multiple!(
        commands.next(),
        assert_position((5.0, 25.0)),
        assert_size((50.0, 2.0))
    );
    assert_position!(commands.next(), (5.0, 27.0));
    assert!(commands.next().is_none());
}

/// A text wraps as soon as it's too wide, even by a single pixel or less.
#[test]
fn slightly_overflowing_text_wraps() {
    // exactly 100 pixels
    assert_eq!(
        draw_in_width("abcd fghij", 100.0),
        (20.0, owned([("abcd fghij", 0.0)]))
    );
    for width in [99.5, 99.0] {
        assert_eq!(
            draw_in_width("abcd fghij", width),
            (40.0, owned([("abcd", 0.0), ("fghij", 20.0)])),
            "in {width} pixels"
        );
    }
}

/// Containers that fit their content are always big enough for it, whatever the rounding errors.
/// The width of the text used to be slightly bigger, which made it wrap.
#[test]
fn text_never_wraps_in_a_container_that_fits_it() {
    for direction in [Direction::LeftToRight, Direction::TopToBottom] {
        for step in 0..500 {
            let character = 3.0 + step as Float * 0.0137;
            let kaolin = Kaolin::new(
                (800, 600),
                COLORS,
                move |text: &str, _: &TextStyle<TestColor>| (text.len() as Float * character, 20.0),
            );
            for padding in 0..20 {
                let style = FlexStyle::new()
                    .sizing(sizing!(fit!()))
                    .padding(Padding::all(padding as Float))
                    .layout(Layout::new().direction(direction));
                let commands = kaolin.draw::<()>(|k| {
                    k.styled(style, |k| {
                        k.styled(style, |k| k.text("Hello World", TextStyle::new()))
                    })
                });
                assert_eq!(
                    lines(&commands),
                    [("Hello World", 2.0 * padding as Float)],
                    "{character} pixels per character, {padding} of padding"
                );
            }
        }
    }
}
