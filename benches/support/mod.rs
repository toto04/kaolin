//! Layouts that can be drawn with both Kaolin and Clay.
//!
//! Each [`Scenario`] is described once as plain data, then built through the public API of each
//! library. This guarantees that both are given the same layout, which is what makes the
//! benchmark fair and the results comparable in `tests/clay_parity.rs`.

#![allow(dead_code)] // each target only uses a part of this

pub mod alloc;
pub mod clay;
pub mod kaolin;
pub mod scenarios;

use ::kaolin::utils::floats::Float;

#[derive(Clone, Copy)]
pub enum Size {
    Fit,
    Grow,
    Fixed(Float),
}

#[derive(Clone, Copy)]
pub enum Align {
    Start,
    Center,
    End,
}

/// The subset of the features of a container which is supported by both libraries.
#[derive(Clone, Copy)]
pub struct Flex {
    pub width: Size,
    pub height: Size,
    pub vertical: bool,
    /// Alignment in the direction of the layout
    pub main: Align,
    /// Alignment in the other direction
    pub cross: Align,
    pub gap: u16,
    pub padding: u16,
}

pub enum Element {
    Flex(Flex, Vec<Element>),
    Text(String),
}

pub struct Scenario {
    pub name: &'static str,
    pub window: (u16, u16),
    pub elements: Vec<Element>,
}

impl Scenario {
    /// Number of elements in the layout, without the root
    pub fn node_count(&self) -> usize {
        fn count(elements: &[Element]) -> usize {
            elements
                .iter()
                .map(|element| match element {
                    Element::Flex(_, children) => 1 + count(children),
                    Element::Text(_) => 1,
                })
                .sum()
        }
        count(&self.elements)
    }

    pub fn word_count(&self) -> usize {
        fn count(elements: &[Element]) -> usize {
            elements
                .iter()
                .map(|element| match element {
                    Element::Flex(_, children) => count(children),
                    Element::Text(text) => text.split([' ', '\n']).count(),
                })
                .sum()
        }
        count(&self.elements)
    }
}

/// The same monospaced font is used by both libraries. Returns `(width, height)`.
pub fn measure(text: &str) -> (Float, Float) {
    (text.len() as Float * 6.0, 10.0)
}

/// Same as [`measure`], but spaces don't take any space.
///
/// When deciding if a word fits on a line, Clay also counts the space that comes after it while
/// Kaolin doesn't. This font makes that irrelevant.
pub fn measure_without_spaces(text: &str) -> (Float, Float) {
    let characters = text.bytes().filter(|c| *c != b' ').count();
    (characters as Float * 6.0, 10.0)
}

/// What is common between the render commands of the two libraries.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Rectangle {
        x: Float,
        y: Float,
        width: Float,
        height: Float,
    },
    Text {
        x: Float,
        y: Float,
        text: String,
    },
}
