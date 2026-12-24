//! Text elements, and the wrapping of their content.

use alloc::vec::Vec;
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    style::{KaolinColor, TextStyle},
    utils::floats::Float,
};

/// Where the characters of a text element are.
#[derive(Clone, Copy)]
pub(crate) enum Content<'frame> {
    /// Borrowed from the user for the whole frame.
    Borrowed(&'frame str),
    /// Formatted by Kaolin into the text buffer of the frame.
    Buffered { start: u32, end: u32 },
}

impl<'frame> Content<'frame> {
    pub fn resolve<'a>(&self, buffer: &'a str) -> &'a str
    where
        'frame: 'a,
    {
        match *self {
            Content::Borrowed(text) => text,
            Content::Buffered { start, end } => &buffer[start as usize..end as usize],
        }
    }
}

/// A line of a wrapped text. The offsets are relative to the content of the element.
pub(crate) struct Line {
    pub start: u32,
    pub end: u32,
    pub height: Float,
}

/// Represents a text element in the UI.
pub(crate) struct TextElement<'frame, Color>
where
    Color: KaolinColor,
{
    pub content: Content<'frame>,
    /// The style, where the color has already been resolved.
    pub style: TextStyle<Color>,
    /// Range of the lines of this element in the line buffer of the frame.
    /// Left empty if the whole content fits on a single line.
    pub lines: (u32, u32),
}

/// Width and height of the text without any wrapping, where only newlines are considered.
pub(crate) fn preferred_size(
    content: &str,
    measure: impl Fn(&str) -> (Float, Float),
) -> (Float, Float) {
    content
        .lines()
        .map(measure)
        .fold((0.0, 0.0), |(max_width, total_height), (width, height)| {
            (max_width.max(width), total_height + height)
        })
}

/// The minimum width the text can wrap to without overflowing (i.e. the longest word).
pub(crate) fn minimum_width(content: &str, measure: impl Fn(&str) -> (Float, Float)) -> Float {
    content
        .split_whitespace()
        .map(|word| measure(word).0)
        .fold(0.0, Float::max)
}

/// Whether there's a newline that actually separates two lines.
pub(crate) fn is_multiline(content: &str) -> bool {
    content.trim_end().contains('\n')
}

/// Wraps the text to fit within the given width, pushing the resulting lines to the buffer.
/// Returns the total height of the lines.
///
/// Words that are wider than the available space are not broken and will overflow.
pub(crate) fn wrap(
    content: &str,
    max_width: Float,
    measure: impl Fn(&str) -> (Float, Float),
    lines: &mut Vec<Line>,
) -> Float {
    let mut total_height = 0.0;
    let mut push = |start: usize, end: usize, height: Float| {
        total_height += height;
        lines.push(Line {
            start: start as u32,
            end: end as u32,
            height,
        });
    };

    // the start of the current paragraph, the wrapping restarts at each newline
    let mut paragraph_start = 0;
    while paragraph_start < content.len() {
        let paragraph_end = content[paragraph_start..]
            .find('\n')
            .map_or(content.len(), |i| paragraph_start + i);

        // a line can end only where a new word starts, or at the end of the paragraph
        let break_points = content[paragraph_start..paragraph_end]
            .unicode_word_indices()
            .skip(1) // the first word has to be in the first line duh
            .map(|(i, _)| paragraph_start + i)
            .chain(core::iter::once(paragraph_end));

        // the start of the current line
        let mut start = paragraph_start;
        // the last break point where the line did fit, if we wrap the new line starts here
        let mut last_break = paragraph_start;
        // the end (without trailing spaces) and height of the line up to `last_break`
        let mut end = paragraph_start;
        let mut height = 0.0;

        for break_point in break_points {
            // if we wrap, the new word has to be checked again on its own line
            loop {
                let slice = content[start..break_point].trim_end();
                let (slice_width, slice_height) = measure(slice);

                if start < end && slice_width > max_width {
                    push(start, end, height);
                    start = last_break;
                } else {
                    end = start + slice.len();
                    height = slice_height;
                    break;
                }
            }
            last_break = break_point;
        }
        push(start, end, height);
        paragraph_start = paragraph_end + 1;
    }
    total_height
}
