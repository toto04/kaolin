#![cfg(feature = "embedded")]

use embedded_graphics::{
    image::{Image, ImageRawBE},
    mock_display::MockDisplay,
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::Rectangle,
};
use kaolin::{
    fixed,
    renderers::{KaolinRenderer, embedded::EmbeddedRenderer},
    sizing,
    style::{DefaultColors, FlexStyle, TextStyle, padding::Padding},
};
use u8g2_fonts::{FontRenderer, fonts};

const FONTS: [FontRenderer; 1] = [FontRenderer::new::<fonts::u8g2_font_4x6_tf>()];

/// Containers, text (borrowed and formatted) and images all end up on the display, in the right place.
/// Nothing sets a color, so this also checks that the default ones are used.
#[test]
fn draws_on_a_display() {
    let raw = ImageRawBE::new(&[0b1000_0001; 8], 8);
    let image = Image::new(&raw, Point::zero());
    let label = String::from("abc");

    let mut display = MockDisplay::<BinaryColor>::new();
    display.set_allow_overdraw(true);
    let colors = DefaultColors {
        foreground: BinaryColor::On,
        background: BinaryColor::Off,
    };
    let renderer = EmbeddedRenderer::new(&FONTS, display.bounding_box(), colors);
    renderer.onto(&mut display).draw(|k| {
        k.styled(
            FlexStyle::new()
                .padding(Padding::all(2.0))
                .sizing(sizing!(fixed!(60.0), fixed!(20.0))),
            |k| {
                k.with_element(&image)
                    .text(&label, TextStyle::new())
                    .text_fmt(format_args!("{}%", 42), TextStyle::new())
            },
        )
    });

    assert_eq!(
        display.affected_area(),
        Rectangle::new(Point::zero(), Size::new(60, 20))
    );
    // the image, right after the padding
    for x in 2..10 {
        let expected = BinaryColor::from(x == 2 || x == 9);
        assert_eq!(display.get_pixel(Point::new(x, 2)), Some(expected));
    }
    // the text, on the right of the image
    let text_pixels = Rectangle::new(Point::new(10, 0), Size::new(50, 20))
        .points()
        .filter(|point| display.get_pixel(*point) == Some(BinaryColor::On))
        .count();
    assert!(text_pixels > 10, "only {text_pixels} pixels");
}
