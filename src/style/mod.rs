//! ## Styling
//! Contains types and traits for styling UI elements.
//!
//! This module provides definitions for both Flex Boxes with [`FlexStyle`] and text configuration with [`TextStyle`].

pub mod border;
pub mod layout;
pub mod padding;
pub mod sizing;

use derive_setters::Setters;

use crate::style::layout::Layout;
use crate::style::padding::Padding;
use crate::style::sizing::BoxSizing;
use crate::utils::floats::Float;

/// What can be used as a color: any type that is `Copy + PartialEq + 'static`.
///
/// This is implemented automatically, so colors defined by other crates can be used directly.
/// It's only useful as a shorter bound for functions that work with any color.
pub trait KaolinColor: Copy + PartialEq + 'static {}

impl<Color: Copy + PartialEq + 'static> KaolinColor for Color {}

/// The colors to use where the styles don't set any. Needed to create a [`Kaolin`](crate::Kaolin)
/// instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefaultColors<Color> {
    /// The color of borders, and of text that doesn't inherit a color from its containers.
    pub foreground: Color,
    /// The background color of containers.
    pub background: Color,
}

/// Style for a flex container
#[derive(Clone, Copy, Setters)]
pub struct FlexStyle<Color>
where
    Color: KaolinColor,
{
    /// Set the text color to be inherited by default by all child elements.
    /// Custom elements receive it when they are [rendered](crate::elements::KaolinElement::render).
    #[setters(strip_option)]
    pub color: Option<Color>,
    /// The background color for the flex item
    #[setters(strip_option)]
    pub background_color: Option<Color>,
    /// The layout configuration for the children of the flex item
    pub layout: Layout,
    /// The sizing configuration for the flex item
    pub sizing: BoxSizing,
    /// The padding around the flex item
    pub padding: Padding,
    /// The corner radius for the flex item
    pub corner_radius: Float,
    /// The border configuration for the flex item
    pub border: border::Border<Color>,
}

impl<Color> Default for FlexStyle<Color>
where
    Color: KaolinColor,
{
    fn default() -> Self {
        FlexStyle {
            color: None,
            background_color: None,
            layout: Layout::default(),
            sizing: BoxSizing::default(),
            padding: Padding::default(),
            corner_radius: 0.0,
            border: border::Border::default(),
        }
    }
}

impl<Color> FlexStyle<Color>
where
    Color: KaolinColor,
{
    /// alias for `FlexStyle::default()`
    pub fn new() -> Self {
        FlexStyle::default()
    }

    #[inline]
    pub fn has_horizontal_layout(&self) -> bool {
        self.layout.direction.is_horizontal()
    }

    #[inline]
    pub fn switch_axis<T>(&self, (a, b): (T, T)) -> (T, T) {
        if self.has_horizontal_layout() {
            (a, b)
        } else {
            (b, a)
        }
    }
}

/// Style for a text element.
#[derive(Debug, Clone, Copy, PartialEq, Setters)]
pub struct TextStyle<Color>
where
    Color: KaolinColor,
{
    /// The ID of the font to use for the text element. Intepretation depends on the renderer.
    pub font_id: u32,
    /// The size of the font to use for the text element. (Default: 16.0)
    pub font_size: Float,
    /// Color of the text.
    #[setters(strip_option)]
    pub color: Option<Color>,
}

impl<Color> Default for TextStyle<Color>
where
    Color: KaolinColor,
{
    fn default() -> Self {
        TextStyle {
            font_id: 0,
            font_size: 16.0,
            color: None,
        }
    }
}

impl<Color> TextStyle<Color>
where
    Color: KaolinColor,
{
    /// alias for `TextStyle::default()`
    pub fn new() -> Self {
        TextStyle::default()
    }
}
