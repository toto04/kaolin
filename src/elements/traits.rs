use core::convert::Infallible;

use crate::{
    commands::RenderCommand,
    style::{KaolinColor, sizing::SizingDimensions},
    utils::floats::Float,
};

/// A custom leaf element which can be placed in a Kaolin layout with
/// [`KaolinScope::with_element`](crate::kaolin::scope::KaolinScope::with_element).
///
/// The layout only *borrows* custom elements for the duration of the frame, they are
/// never copied nor boxed. For this reason all the methods take `&self`: anything
/// computed during the layout is handed back to the element when it is rendered.
///
/// `CustomData` is the payload carried by [`RenderCommand::Custom`]. It has to be the
/// same for all the custom elements used with a given renderer.
///
/// ```
/// use kaolin::{
///     Kaolin, commands::RenderCommand, elements::KaolinElement, fixed,
///     style::{KaolinColor, TextStyle, sizing::SizingDimensions},
///     utils::floats::Float,
/// };
///
/// #[derive(Debug, Default, Clone, Copy, PartialEq)]
/// struct Mono(bool);
/// impl KaolinColor for Mono {}
///
/// /// A gauge, which the renderer will draw knowing only the percentage
/// struct Gauge { percent: u8 }
///
/// impl KaolinElement<Mono, u8> for Gauge {
///     fn get_sizing_dimensions(&self) -> (SizingDimensions, SizingDimensions) {
///         (fixed!(50.0).into(), fixed!(10.0).into())
///     }
///
///     fn render(
///         &self,
///         (x, y): (Float, Float),
///         (width, height): (Float, Float),
///         _index: usize,
///         _inherited_color: Mono,
///     ) -> RenderCommand<'_, Mono, u8> {
///         RenderCommand::Custom { x, y, width, height, data: self.percent }
///     }
/// }
///
/// let kaolin = Kaolin::new((128, 64), |text: &str, _: &TextStyle<Mono>| {
///     (text.len() as Float * 6.0, 10.0)
/// });
/// let gauge = Gauge { percent: 42 };
/// let commands = kaolin.draw(|k| k.with_element(&gauge));
/// assert!(matches!(
///     commands.iter().next(),
///     Some(RenderCommand::Custom { data: 42, .. })
/// ));
/// ```
pub trait KaolinElement<Color, CustomData = Infallible>
where
    Color: KaolinColor,
{
    /// The sizing behavior of the element, in the form `(width, height)`.
    ///
    /// Any [`Sizing`](crate::style::sizing::Sizing) can be converted to a [`SizingDimensions`].
    fn get_sizing_dimensions(&self) -> (SizingDimensions, SizingDimensions);

    /// Produces one of the render commands of the element.
    ///
    /// This is called once for each `index` in `0..self.command_count()`. `offsets` and
    /// `size` are the final values computed by the layout, in absolute coordinates.
    ///
    /// `inherited_color` is the one set by the closest container with a
    /// [`color`](crate::style::FlexStyle::color), or the default foreground color. It's the same
    /// that a text in place of this element would have, using it is up to the element.
    fn render(
        &self,
        offsets: (Float, Float),
        size: (Float, Float),
        index: usize,
        inherited_color: Color,
    ) -> RenderCommand<'_, Color, CustomData>;

    /// How many commands are needed to draw the element, `1` by default.
    fn command_count(&self) -> usize {
        1
    }

    /// The height of the content of the element, once its width is final.
    ///
    /// This should not consider any bound, as the returned value is always clamped to
    /// the minimum and maximum height from [`Self::get_sizing_dimensions`].
    #[allow(unused_variables)]
    fn fit_height_unbound(&self, final_width: Float) -> Float {
        0.0
    }
}
