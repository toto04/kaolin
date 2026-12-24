//! Clay always uses `f32`, so everything is converted when `Float` is an `f64`.

#![allow(clippy::unnecessary_cast)] // they are only needed with `float64`

use super::*;
use clay_layout::{
    Clay, Clay_GetCurrentContext, Clay_SetCullingEnabled, Clay_SetCurrentContext,
    Clay_SetMaxElementCount, Clay_SetMaxMeasureTextCacheWordCount, ClayLayoutScope, Color,
    Declaration, fit, fixed, grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding, Sizing},
    render_commands::{RenderCommand, RenderCommandConfig},
    text::TextConfig,
};

/// Clay allocates all of its memory at the beginning, based on these limits.
#[derive(Clone, Copy)]
pub struct Limits {
    pub elements: usize,
    pub words: usize,
}

impl Limits {
    /// The limits that Clay uses if they are not set
    pub const DEFAULT: Limits = Limits {
        elements: 8192,
        words: 16384,
    };

    /// Just enough for the given scenario, i.e. the least memory we can make Clay use.
    pub fn minimum_for(scenario: &Scenario, command_count: usize) -> Self {
        // The same limit is shared by elements, render commands, and lines of text.
        // Clay wastes one item in some arrays and needs some for the root, hence the margin
        let elements = scenario.node_count().max(command_count) + 4;
        // The number of words can't go below the number of buckets of an hashmap
        let words = (scenario.word_count() + 4).max(32);
        Limits { elements, words }
    }
}

/// Clay relies on global state: there can't be two of these at the same time, not even in
/// different threads.
pub fn new(
    scenario: &Scenario,
    limits: Limits,
    measure: impl Fn(&str) -> (Float, Float) + 'static,
) -> Clay {
    let (width, height) = scenario.window;
    // SAFETY: with no current context, these set the values used to create the next one
    unsafe {
        Clay_SetCurrentContext(std::ptr::null_mut());
        Clay_SetMaxElementCount(limits.elements as i32);
        Clay_SetMaxMeasureTextCacheWordCount(limits.words as i32);
    }
    let mut clay = Clay::new((f32::from(width), f32::from(height)).into());
    clay.set_measure_text_function(move |text, _| {
        let (width, height) = measure(text);
        (width as f32, height as f32).into()
    });
    // SAFETY: the context has just been created. Kaolin never skips elements outside of the
    // window, so Clay shouldn't either.
    unsafe {
        assert!(!Clay_GetCurrentContext().is_null());
        Clay_SetCullingEnabled(false);
    }
    clay
}

/// Draws a frame, calling the function for each render command.
pub fn draw(clay: &mut Clay, scenario: &Scenario, f: impl FnMut(RenderCommand<'_, (), ()>)) {
    let mut scope = clay.begin::<(), ()>();
    add(&mut scope, &scenario.elements);
    scope.end().for_each(f);
}

fn add<'c: 'a, 'a>(scope: &mut ClayLayoutScope<'c, 'a, (), ()>, elements: &'a [Element]) {
    for element in elements {
        match element {
            Element::Text(text) => scope.text(text, TextConfig::new().end()),
            Element::Flex(flex, children) => {
                scope.with(&declaration(flex), |scope| add(scope, children))
            }
        }
    }
}

fn declaration<'a>(flex: &Flex) -> Declaration<'a, (), ()> {
    let (x, y) = if flex.vertical {
        (flex.cross, flex.main)
    } else {
        (flex.main, flex.cross)
    };
    let mut declaration = Declaration::new();
    declaration
        .background_color(Color::rgb(1.0, 1.0, 1.0))
        .layout()
        .width(sizing(flex.width))
        .height(sizing(flex.height))
        .padding(Padding::all(flex.padding))
        .child_gap(flex.gap)
        .direction(if flex.vertical {
            LayoutDirection::TopToBottom
        } else {
            LayoutDirection::LeftToRight
        })
        .child_alignment(Alignment::new(
            match x {
                Align::Start => LayoutAlignmentX::Left,
                Align::Center => LayoutAlignmentX::Center,
                Align::End => LayoutAlignmentX::Right,
            },
            match y {
                Align::Start => LayoutAlignmentY::Top,
                Align::Center => LayoutAlignmentY::Center,
                Align::End => LayoutAlignmentY::Bottom,
            },
        ))
        .end();
    declaration
}

fn sizing(size: Size) -> Sizing {
    match size {
        Size::Fit => fit!(),
        Size::Grow => grow!(),
        Size::Fixed(size) => fixed!(size as f32),
    }
}

pub fn commands(scenario: &Scenario, measure: fn(&str) -> (Float, Float)) -> Vec<Command> {
    let mut clay = new(scenario, Limits::DEFAULT, measure);
    let mut commands = Vec::new();
    draw(&mut clay, scenario, |command| {
        let bounds = command.bounding_box;
        match command.config {
            RenderCommandConfig::Rectangle(_) => commands.push(Command::Rectangle {
                x: bounds.x as Float,
                y: bounds.y as Float,
                width: bounds.width as Float,
                height: bounds.height as Float,
            }),
            // Clay may leave spaces around the text, and also renders empty lines
            RenderCommandConfig::Text(text) if !text.text.trim().is_empty() => {
                commands.push(Command::Text {
                    x: bounds.x as Float,
                    y: bounds.y as Float,
                    text: text.text.trim().into(),
                })
            }
            _ => {}
        }
    });
    commands
}
