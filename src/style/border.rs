use derive_setters::Setters;

use crate::{style::KaolinColor, utils::floats::Float};

/// Border for the flex container.
#[derive(Debug, Clone, Copy, PartialEq, Setters)]
pub struct Border<Color>
where
    Color: KaolinColor,
{
    /// The width of the border. (Default: 0.0)
    pub width: Float,
    /// The color of the border. If not set, it's the default foreground color: unlike the color
    /// of text, it's not inherited.
    #[setters(strip_option)]
    pub color: Option<Color>,
}

impl<Color> Default for Border<Color>
where
    Color: KaolinColor,
{
    fn default() -> Self {
        Border {
            width: 0.0,
            color: None,
        }
    }
}

impl<Color> Border<Color>
where
    Color: KaolinColor,
{
    /// alias for `Border::default()`
    pub fn new() -> Self {
        Border::default()
    }
}
