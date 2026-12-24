# Kaolin

A flexible, immediate-mode UI layout library for Rust, inspired by [Clay](https://github.com/nicbarker/clay). Describe your interface with nested closures, and Kaolin computes where everything goes. It's `no_std`, renderer-agnostic, and designed for devices with little memory.

> [!CAUTION]
>
> ## WORK IN PROGRESS
>
> This library is under active development, and still in its infancy
>
> There **WILL** be breaking changes, use at your own risk

## Features

- **Immediate-mode**: the whole UI is declared again at each frame, there's no state to keep in sync
- **Flex-box style layouts**: elements can fit their content, grow to fill the space, or have a fixed size
- **Text wrapping**: with support for multiple lines, and any font you can measure
- **Made for embedded**: `no_std`, no copies of your strings, and [no heap allocations](#memory) once it's warmed up
- **Bring your own renderer**: [embedded-graphics](https://docs.rs/embedded-graphics) and [Raylib](https://docs.rs/raylib) are supported out of the box

## Getting started

```toml
[dependencies]
kaolin = { version = "0.2", features = ["embedded"] }
```

| Feature | What it does |
|---|---|
| `embedded` | Renderer for any `embedded-graphics` display, with `u8g2` fonts |
| `raylib` | Renderer for desktop windows |
| `float64` | Uses `f64` instead of `f32` for all the calculations |

Kaolin works on stable Rust, and needs an allocator (`alloc`).

There are two complete examples: `cargo run --example embedded --features embedded` (which needs [SDL2](https://github.com/embedded-graphics/simulator#setup) to simulate the display) and `cargo run --example raylib --features raylib`.

## Usage

With one of the included renderers, all you need to do is to describe the layout:

```rust,ignore
let colors = DefaultColors { foreground: BinaryColor::On, background: BinaryColor::Off };
let renderer = EmbeddedRenderer::new(&FONTS, display.bounding_box(), colors);

renderer.onto(&mut display).draw(|k| {
    k.styled(
        FlexStyle::new()
            .layout(Layout::new().alignment(Alignment::Center).gap(4.0))
            .sizing(sizing!(grow!())),
        |k| {
            k.text("Hello, World!", TextStyle::new().font_id(1))
                .with_element(&image)
        },
    )
});
```

Under the hood renderers use the `Kaolin` struct, which only needs to know how big the window is, which colors to use by default, and how to measure text. This is a complete program, that prints what should be drawn:

```rust
use kaolin::{
    Kaolin, fit, fixed, grow, sizing,
    commands::RenderCommand,
    style::{DefaultColors, FlexStyle, TextStyle, layout::{Direction, Layout}, padding::Padding},
    utils::floats::Float,
};

// colors can be of any type, usually it's the one of the graphics library you're using
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rgb(u8, u8, u8);

let colors = DefaultColors { foreground: Rgb(255, 255, 255), background: Rgb(0, 0, 0) };
let kaolin = Kaolin::new((320, 240), colors, |text: &str, style: &TextStyle<Rgb>| {
    (text.len() as Float * style.font_size / 2.0, style.font_size)
});

let commands = kaolin.draw::<()>(|k| {
    k.styled(
        FlexStyle::new()
            .layout(Layout::new().direction(Direction::TopToBottom).gap(8.0))
            .sizing(sizing!(grow!())),
        |k| {
            // a header, as wide as the window and as tall as its content
            k.styled(
                FlexStyle::new()
                    .background_color(Rgb(0, 0, 80))
                    .padding(Padding::all(8.0))
                    .sizing(sizing!(grow!(), fit!())),
                |k| k.text("Header", TextStyle::new().color(Rgb(255, 200, 0))),
            )
            // and two columns that share the space that's left
            .styled(FlexStyle::new().sizing(sizing!(grow!())), |k| {
                k.styled(FlexStyle::new().sizing(sizing!(fixed!(100.0), grow!())), |k| {
                    k.text("Sidebar", TextStyle::new())
                })
                .styled(FlexStyle::new().sizing(sizing!(grow!())), |k| {
                    k.text("Some long content, which will wrap if needed", TextStyle::new())
                })
            })
        },
    )
});

for command in &commands {
    match command {
        RenderCommand::DrawRectangle { x, y, width, height, color, .. } => {
            println!("{width}x{height} rectangle at {x},{y}, colored {color:?}")
        }
        RenderCommand::DrawText { text, x, y, color, .. } => {
            println!("{text} at {x},{y}, colored {color:?}")
        }
        RenderCommand::Custom { .. } => unreachable!(),
    }
}
```

### Elements

Inside of `draw` you are given a scope (`k`), whose methods add an element and return the scope itself. Elements are placed in the order they are added.

| Method | Adds |
|---|---|
| `k.styled(style, \|k\| ...)` | a container, whose content is defined by the closure |
| `k.centered(\|k\| ...)` | a container that fills the available space, with its content in the middle |
| `k.text("...", style)` | some text, which is only borrowed |
| `k.text_fmt(format_args!("..."), style)` | some text which is created on the spot |
| `k.with_element(&element)` | an image, or [your own element](#custom-elements) |

To add a variable number of elements, use `fold`. To add something only sometimes, use `if`:

```rust
# use kaolin::{Kaolin, style::{DefaultColors, TextStyle}};
# let colors = DefaultColors { foreground: true, background: false };
# let kaolin = Kaolin::new((320, 240), colors, |_: &str, _: &TextStyle<bool>| (0.0, 0.0));
let names = vec![String::from("Ada"), String::from("Grace")];
let commands = kaolin.draw::<()>(|k| {
    let k = names.iter().enumerate().fold(k, |k, (i, name)| {
        k.text_fmt(format_args!("{i}. "), TextStyle::new())
            .text(name, TextStyle::new())
    });
    if names.is_empty() {
        k.text("Nobody's here", TextStyle::new())
    } else {
        k
    }
});
# assert_eq!(commands.len(), 4);
```

### Text and lifetimes

Text is never copied: `k.text` keeps a reference to your string, and each line in the render commands is a slice of it. This means that strings need to be created **before** calling `draw`, as they have to outlive the frame.

For text that you only need to show, like the value of a sensor, `k.text_fmt` is easier to use and doesn't need a temporary `String` either.

```rust
# use kaolin::{Kaolin, style::{DefaultColors, TextStyle}};
# let colors = DefaultColors { foreground: true, background: false };
# let kaolin = Kaolin::new((320, 240), colors, |_: &str, _: &TextStyle<bool>| (0.0, 0.0));
let (room, temperature) = (String::from("Kitchen"), 21.54);
kaolin.draw::<()>(|k| {
    k.text("Room: ", TextStyle::new())
        .text(&room, TextStyle::new())
        .text_fmt(format_args!("{temperature:.1} °C"), TextStyle::new())
    // k.text(&format!("{temperature:.1} °C"), ...) wouldn't compile
});
```

### Sizing

`sizing!(width, height)` defines how big a container should be. `sizing!(size)` uses the same for both, and `sizing!(width: size)` or `sizing!(height: size)` leaves the other one as the default (`fit!()`).

| Macro | The container is |
|---|---|
| `fixed!(size)` | always of that size |
| `fit!()` | as big as its content |
| `fit!(max)`, `fit!(min, max)` | as big as its content, within some limits |
| `grow!()` | as big as possible, sharing the space equally with its siblings |
| `grow!(factor)` | same, but with the space assigned proportionally to the factor. With `0.0` it leaves the free space next to its siblings to them |
| `grow!(factor, min, max)` | same, within some limits |

When there's not enough space the widest elements are the first to shrink, and text wraps. Heights never shrink, things that don't fit will overflow.

### Layout

How a container places its children:

```rust
# use kaolin::style::{FlexStyle, border::Border, layout::*, padding::Padding};
# #[derive(Clone, Copy, PartialEq)]
# struct Rgb(u8, u8, u8);
let style = FlexStyle::new()
    .layout(
        Layout::new()
            .direction(Direction::LeftToRight) // or TopToBottom
            .justification(Justification::Center) // same direction: Start, End, Center, SpaceBetween, SpaceAround
            .alignment(Alignment::End) // the other direction: Start, End, Center
            .gap(10.0), // minimum space between children
    )
    .padding(Padding::all(16.0)) // see also `hor_ver`, `left`...
    .color(Rgb(255, 255, 255)) // default for the text inside, at any depth
    .background_color(Rgb(0, 0, 0))
    .corner_radius(8.0)
    .border(Border::new().width(2.0).color(Rgb(255, 0, 0)));
```

Renderers may not support everything: at the moment corner radii are ignored by both of the included ones, and borders by the Raylib one.

### Known limitations

- `Direction::RightToLeft` and `BottomToTop` are the same as `LeftToRight` and `TopToBottom`, the order isn't reversed yet
- `Alignment::Stretch` is the same as `Start`, use `grow!()` on the children instead
- `Justification::SpaceBetween` doesn't consider the padding of the container, use a `grow!()` spacer instead
- Containers can shrink to be smaller than what they contain, set a minimum size to avoid it

## Custom renderers

Implement `KaolinRenderer`, or just use the `Kaolin` struct like in the example above. Rendering means iterating over the commands, in order. Any `Copy + PartialEq + 'static` type can be a color, so you can directly use the one of your graphics library. `src/renderers/embedded` is a good starting point.

## Custom elements

Anything that implements `KaolinElement` can be added to a layout with `k.with_element(&element)`. Elements define their own size, and can either use the existing commands or emit `RenderCommand::Custom` with some data for the renderer. They also receive the color inherited from their container. The documentation of the trait has an example.

## Memory

Kaolin uses three buffers, that are allocated once and then reused by every frame. For each element in the layout you need 88 bytes on a 32-bit device, plus 12 bytes for each line of text that had to wrap. In the end, a typical screen with 23 elements takes about 2 KB.

The buffers grow when needed, which temporarily takes more memory than necessary. If you know how big your layouts are, you can allocate them once and for all:

```rust
use kaolin::kaolin::Capacity;
# use kaolin::{Kaolin, style::{DefaultColors, TextStyle}};
# let colors = DefaultColors { foreground: true, background: false };
# let kaolin = Kaolin::new((320, 240), colors, |_: &str, _: &TextStyle<bool>| (0.0, 0.0));

// with the embedded renderer, `renderer.kaolin().reserve(...)`
kaolin.reserve(Capacity {
    nodes: 40,       // elements, plus one
    lines: 10,       // lines of the texts that need more than one
    text_bytes: 100, // only for `text_fmt`
});
```

To find the right values run your application without reserving anything, and see what `kaolin.capacity()` returns after having shown every screen.

[BENCHMARKS.md](https://github.com/toto04/kaolin/blob/main/docs/BENCHMARKS.md) has a comparison with Clay.

## Contributing

Contributions are welcome! Please feel free to submit issues, feature requests, or pull requests.

- [ARCHITECTURE.md](https://github.com/toto04/kaolin/blob/main/docs/ARCHITECTURE.md) explains how the layout is computed, and why things are the way they are
- [AGENTS.md](https://github.com/toto04/kaolin/blob/main/AGENTS.md) is a summary of commands and conventions, written for coding agents but useful to anyone

## License

See the [LICENSE](https://github.com/toto04/kaolin/blob/main/LICENSE) file for details.

## Inspiration

Kaolin is heavily inspired by [Clay](https://github.com/nicbarker/clay), bringing similar concepts to the Rust ecosystem.
