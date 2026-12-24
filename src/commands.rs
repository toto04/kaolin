//! ## Commands
//! Definitions of the rendering commands that will be used to draw the UI elements.
//! Those should be used as a reference for implementing custom renderers.

use core::convert::Infallible;

use crate::{elements::NodeKind, kaolin::frame::Frame, style::KaolinColor, utils::floats::Float};

/// The border of a rectangle, there's nothing to draw if the width is zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectangleBorder<Color> {
    /// The width of the border.
    pub width: Float,
    /// The color of the border.
    pub color: Color,
}

/// A single rendering command.
#[derive(Debug, Clone, Copy)]
pub enum RenderCommand<'a, Color, CustomData = Infallible>
where
    Color: KaolinColor,
{
    /// Draws a rectangle on the screen.
    DrawRectangle {
        /// The absolute x position of the rectangle.
        x: Float,
        /// The absolute y position of the rectangle.
        y: Float,
        /// The width of the rectangle.
        width: Float,
        /// The height of the rectangle.
        height: Float,
        /// The background color of the rectangle.
        color: Color,
        /// The corner radius of the rectangle.
        corner_radius: Float,
        /// The border settings of the rectangle (width, color).
        border: RectangleBorder<Color>,
    },
    /// Draws text on the screen.
    ///
    /// Multiple DrawText commands can be issued to draw a single text element
    /// on different lines.
    DrawText {
        /// The text to be drawn, in a single line.
        ///
        /// This is a slice of the same string that was passed to
        /// [`KaolinScope::text`](crate::kaolin::scope::KaolinScope::text), nothing is copied.
        text: &'a str,
        /// The absolute x position of the text.
        x: Float,
        /// The absolute y position of the text.
        y: Float,
        /// The font ID of the text, passed through from the style.
        /// Interpretation of this value depends on the renderer.
        font_id: u32,
        /// The font size of the text.
        font_size: Float,
        /// The color of the text.
        color: Color,
    },

    /// A custom render command, which carries arbitrary data for the renderer to interpret.
    Custom {
        /// The absolute x position of the custom element.
        x: Float,
        /// The absolute y position of the custom element.
        y: Float,
        /// The width of the custom element.
        width: Float,
        /// The height of the custom element.
        height: Float,
        /// The custom data associated with the element.
        data: CustomData,
    },
}

impl<Color, CustomData> PartialEq for RenderCommand<'_, Color, CustomData>
where
    Color: KaolinColor,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (
                RenderCommand::DrawRectangle {
                    x,
                    y,
                    width,
                    height,
                    color,
                    corner_radius,
                    ..
                },
                RenderCommand::DrawRectangle {
                    x: other_x,
                    y: other_y,
                    width: other_width,
                    height: other_height,
                    color: other_color,
                    corner_radius: other_corner_radius,
                    ..
                },
            ) => {
                x == other_x
                    && y == other_y
                    && width == other_width
                    && height == other_height
                    && color == other_color
                    && corner_radius == other_corner_radius
            }
            (
                RenderCommand::DrawText {
                    text,
                    x,
                    y,
                    font_id,
                    font_size,
                    color,
                },
                RenderCommand::DrawText {
                    text: other_text,
                    x: other_x,
                    y: other_y,
                    font_id: other_font_id,
                    font_size: other_font_size,
                    color: other_color,
                },
            ) => {
                text == other_text
                    && x == other_x
                    && y == other_y
                    && font_id == other_font_id
                    && font_size == other_font_size
                    && color == other_color
            }
            _ => false,
        }
    }
}

/// A computed layout, ready to be rendered.
///
/// Commands are not stored anywhere, they are generated while iterating with [`Self::iter`]
/// (or `for command in &commands`), and should be processed in order.
///
/// Dropping this gives the memory back to the [`Kaolin`](crate::Kaolin) instance it comes
/// from, so that it can be reused by the next frame.
pub struct RenderCommands<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    frame: Frame<'frame, Color, CustomData>,
}

impl<'frame, Color, CustomData> RenderCommands<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    /// Creates a new set of render commands, from a frame whose layout was already computed.
    pub(crate) fn new(frame: Frame<'frame, Color, CustomData>) -> Self {
        RenderCommands { frame }
    }

    /// Iterates over the render commands, in the order they should be drawn.
    pub fn iter(&self) -> Iter<'_, 'frame, Color, CustomData> {
        Iter {
            frame: &self.frame,
            node: 1, // the root only represents the window, it's not rendered
            index: 0,
            text_offset: 0.0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    /// The number of render commands. This has to walk through the whole layout.
    pub fn len(&self) -> usize {
        self.iter().count()
    }
}

impl<'a, 'frame, Color, CustomData> IntoIterator for &'a RenderCommands<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    type Item = RenderCommand<'a, Color, CustomData>;
    type IntoIter = Iter<'a, 'frame, Color, CustomData>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterator over the render commands of a layout. See [`RenderCommands::iter`].
pub struct Iter<'a, 'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    frame: &'a Frame<'frame, Color, CustomData>,
    /// Index of the current node.
    node: usize,
    /// Index of the next command within the current node, for nodes with more than one.
    index: usize,
    /// Height of the lines of the current node that have been already rendered.
    text_offset: Float,
}

impl<Color, CustomData> Iter<'_, '_, Color, CustomData>
where
    Color: KaolinColor,
{
    fn next_node(&mut self) {
        self.node += 1;
        self.index = 0;
        self.text_offset = 0.0;
    }
}

impl<'a, Color, CustomData> Iterator for Iter<'a, '_, Color, CustomData>
where
    Color: KaolinColor,
{
    type Item = RenderCommand<'a, Color, CustomData>;

    fn next(&mut self) -> Option<Self::Item> {
        let frame = self.frame;
        loop {
            let node = frame.nodes.get(self.node)?;
            match &node.kind {
                NodeKind::Flex(flex) => {
                    self.next_node();
                    return Some(RenderCommand::DrawRectangle {
                        x: node.x,
                        y: node.y,
                        width: node.width,
                        height: node.height,
                        color: flex.background_color,
                        corner_radius: flex.corner_radius,
                        border: flex.border,
                    });
                }
                NodeKind::Text(element) => {
                    let content = element.content.resolve(&frame.text);
                    let lines = &frame.lines[element.lines.0 as usize..element.lines.1 as usize];

                    let y = node.y + self.text_offset;
                    let text = if let Some(line) = lines.get(self.index) {
                        self.index += 1;
                        self.text_offset += line.height;
                        &content[line.start as usize..line.end as usize]
                    } else {
                        // either there are no more lines, or everything was on a single one
                        self.next_node();
                        if lines.is_empty() { content } else { "" }
                    }
                    .trim();

                    if !text.is_empty() {
                        return Some(RenderCommand::DrawText {
                            text,
                            x: node.x,
                            y,
                            font_id: element.style.font_id,
                            font_size: element.style.font_size,
                            color: element
                                .style
                                .color
                                .unwrap_or(frame.default_colors().foreground),
                        });
                    }
                }
                NodeKind::Custom {
                    element,
                    inherited_color,
                } => {
                    if self.index < element.command_count() {
                        self.index += 1;
                        return Some(element.render(
                            (node.x, node.y),
                            (node.width, node.height),
                            self.index - 1,
                            *inherited_color,
                        ));
                    }
                    self.next_node();
                }
            }
        }
    }
}
