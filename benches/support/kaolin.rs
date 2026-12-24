use super::*;
use ::kaolin::{
    Kaolin,
    commands::{RenderCommand, RenderCommands},
    fit, fixed, grow,
    kaolin::scope::KaolinScope,
    style::{
        DefaultColors, FlexStyle, TextStyle,
        layout::{Alignment, Direction, Justification, Layout},
        padding::Padding,
        sizing::{BoxSizing, Sizing},
    },
};

/// Same size as the colors of most displays used with embedded devices
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb565(pub u16);

pub const COLORS: DefaultColors<Rgb565> = DefaultColors {
    foreground: Rgb565(0xffff),
    background: Rgb565(0),
};

pub fn new(
    scenario: &Scenario,
    measure: impl Fn(&str) -> (Float, Float) + 'static,
) -> Kaolin<Rgb565> {
    let (width, height) = scenario.window;
    Kaolin::new((width.into(), height.into()), COLORS, move |text, _| {
        measure(text)
    })
}

pub fn draw<'a>(kaolin: &Kaolin<Rgb565>, scenario: &'a Scenario) -> RenderCommands<'a, Rgb565, ()> {
    kaolin.draw(|k| add(k, &scenario.elements))
}

fn add<'a>(k: KaolinScope<'a, Rgb565, ()>, elements: &'a [Element]) -> KaolinScope<'a, Rgb565, ()> {
    elements.iter().fold(k, |k, element| match element {
        Element::Text(text) => k.text(text, TextStyle::new()),
        Element::Flex(flex, children) => k.styled(style(flex), |k| add(k, children)),
    })
}

fn style(flex: &Flex) -> FlexStyle<Rgb565> {
    FlexStyle::new()
        .background_color(Rgb565(1))
        .sizing(BoxSizing {
            width: sizing(flex.width),
            height: sizing(flex.height),
        })
        .padding(Padding::all(flex.padding.into()))
        .layout(
            Layout::new()
                .direction(if flex.vertical {
                    Direction::TopToBottom
                } else {
                    Direction::LeftToRight
                })
                .justification(match flex.main {
                    Align::Start => Justification::Start,
                    Align::Center => Justification::Center,
                    Align::End => Justification::End,
                })
                .alignment(match flex.cross {
                    Align::Start => Alignment::Start,
                    Align::Center => Alignment::Center,
                    Align::End => Alignment::End,
                })
                .gap(flex.gap.into()),
        )
}

fn sizing(size: Size) -> Sizing {
    match size {
        Size::Fit => fit!(),
        Size::Grow => grow!(),
        Size::Fixed(size) => fixed!(size),
    }
}

pub fn commands(scenario: &Scenario, measure: fn(&str) -> (Float, Float)) -> Vec<Command> {
    let kaolin = new(scenario, measure);
    draw(&kaolin, scenario)
        .iter()
        .map(|command| match command {
            RenderCommand::DrawRectangle {
                x,
                y,
                width,
                height,
                ..
            } => Command::Rectangle {
                x,
                y,
                width,
                height,
            },
            RenderCommand::DrawText { text, x, y, .. } => Command::Text {
                x,
                y,
                text: text.into(),
            },
            RenderCommand::Custom { .. } => unreachable!("scenarios have no custom elements"),
        })
        .collect()
}
