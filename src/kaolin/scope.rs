use crate::{
    elements::{KaolinElement, text::Content},
    grow,
    kaolin::frame::Frame,
    sizing,
    style::{
        FlexStyle, KaolinColor, TextStyle,
        layout::{Alignment, Justification, Layout},
    },
};

/// The contents of a container, while they are being declared.
///
/// Each method adds an element, and returns the scope so that calls can be chained.
/// Scopes can't be created directly, the first one is given by [`Kaolin::draw`](crate::Kaolin::draw).
pub struct KaolinScope<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    frame: Frame<'frame, Color, CustomData>,
    /// The color inherited by the elements in this scope.
    color: Color,
}

impl<'frame, Color, CustomData: 'frame> KaolinScope<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    /// Creates the root scope, this is where the layout tree begins.
    pub(super) fn new(frame: Frame<'frame, Color, CustomData>) -> Self {
        KaolinScope {
            frame,
            color: Color::default_foreground_color(),
        }
    }

    /// Consumes the scope to get back the frame, with all the elements that were added.
    pub(super) fn conclude(self) -> Frame<'frame, Color, CustomData> {
        self.frame
    }

    /// ### Create a child container within this element
    ///
    /// This function allows you to set the style for the child flex container,
    /// along with a function which takes a new scope as an argument, allowing you
    /// to recursively set the contents of the child container.
    ///
    /// The scope gets also passed through and returned for chaining sibling
    /// elements.
    ///
    /// Example:
    /// ```
    /// # use kaolin::{Kaolin, style::{FlexStyle, KaolinColor, TextStyle}};
    /// # #[derive(Debug, Default, Clone, Copy, PartialEq)]
    /// # struct Mono(bool);
    /// # impl KaolinColor for Mono {}
    /// # let kaolin = Kaolin::new((128, 64), |_: &str, _: &TextStyle<Mono>| (0.0, 0.0));
    /// let commands = kaolin.draw::<()>(|k| {
    ///     k.styled(FlexStyle::new(), |k| {
    ///         k.text("Hello, world!", TextStyle::new()) // inside the new child
    ///     })
    ///     .text("Hello from the parent!", TextStyle::new()) // inside the parent, after the child
    /// });
    /// ```
    pub fn styled(
        mut self,
        style: FlexStyle<Color>,
        contents: impl FnOnce(
            KaolinScope<'frame, Color, CustomData>,
        ) -> KaolinScope<'frame, Color, CustomData>,
    ) -> Self {
        let index = self.frame.open_flex(&style);
        let mut frame = contents(KaolinScope {
            frame: self.frame,
            color: style.color.unwrap_or(self.color),
        })
        .conclude();
        frame.close_flex(index);
        KaolinScope {
            frame,
            color: self.color,
        }
    }

    /// Shorthand for a container that fills the available space, with its contents in the middle.
    pub fn centered(
        self,
        contents: impl FnOnce(
            KaolinScope<'frame, Color, CustomData>,
        ) -> KaolinScope<'frame, Color, CustomData>,
    ) -> Self {
        let style = FlexStyle::new()
            .layout(
                Layout::new()
                    .alignment(Alignment::Center)
                    .justification(Justification::Center),
            )
            .sizing(sizing!(grow!()));
        self.styled(style, contents)
    }

    /// ### Add a text element to the current scope
    ///
    /// This function allows you to add a text element to the current scope.
    /// The text element will be added as a child of the current flex container for which the scope was created.
    ///
    /// The content is borrowed, not copied, so it must outlive the frame. String literals
    /// are always fine, anything else has to be created before starting to draw. For text that only
    /// makes sense while drawing (e.g. inside of a loop) see [`Self::text_fmt`].
    ///
    /// ```
    /// # use kaolin::{Kaolin, style::{FlexStyle, KaolinColor, TextStyle}};
    /// # #[derive(Debug, Default, Clone, Copy, PartialEq)]
    /// # struct Mono(bool);
    /// # impl KaolinColor for Mono {}
    /// # let kaolin = Kaolin::new((128, 64), |_: &str, _: &TextStyle<Mono>| (0.0, 0.0));
    /// let name = String::from("Kaolin");
    /// let commands = kaolin.draw::<()>(|k| {
    ///     k.text("Hello, ", TextStyle::new())
    ///         .styled(FlexStyle::new(), |k| k.text(&name, TextStyle::new()))
    /// });
    /// ```
    ///
    /// Trying to borrow something that is created while drawing is an error:
    ///
    /// ```compile_fail,E0515
    /// # use kaolin::{Kaolin, style::{FlexStyle, KaolinColor, TextStyle}};
    /// # #[derive(Debug, Default, Clone, Copy, PartialEq)]
    /// # struct Mono(bool);
    /// # impl KaolinColor for Mono {}
    /// # let kaolin = Kaolin::new((128, 64), |_: &str, _: &TextStyle<Mono>| (0.0, 0.0));
    /// let commands = kaolin.draw::<()>(|k| k.text(&format!("{}%", 42), TextStyle::new()));
    /// ```
    pub fn text(mut self, content: &'frame str, style: TextStyle<Color>) -> Self {
        let style = self.resolve_color(style);
        self.frame.push_text(Content::Borrowed(content), style);
        self
    }

    /// ### Add a formatted text element to the current scope
    ///
    /// Same as [`Self::text`], but for text that is created while drawing. It is written to a
    /// buffer which is reused by each frame, without creating a temporary `String`.
    ///
    /// ```
    /// # use kaolin::{Kaolin, style::{FlexStyle, KaolinColor, TextStyle}};
    /// # #[derive(Debug, Default, Clone, Copy, PartialEq)]
    /// # struct Mono(bool);
    /// # impl KaolinColor for Mono {}
    /// # let kaolin = Kaolin::new((128, 64), |_: &str, _: &TextStyle<Mono>| (0.0, 0.0));
    /// let commands = kaolin.draw::<()>(|k| {
    ///     (1..=3).fold(k, |k, i| {
    ///         k.text_fmt(format_args!("Item {i}"), TextStyle::new())
    ///     })
    /// });
    /// ```
    pub fn text_fmt(mut self, content: core::fmt::Arguments, style: TextStyle<Color>) -> Self {
        let style = self.resolve_color(style);
        self.frame.push_text_fmt(content, style);
        self
    }

    fn resolve_color(&self, style: TextStyle<Color>) -> TextStyle<Color> {
        style.color(style.color.unwrap_or(self.color))
    }

    /// ### Add a custom element to the current scope
    ///
    /// This function allows you to add any element implementing the [`KaolinElement`] trait
    /// to the current scope. Like for [`Self::text`], the element is only borrowed.
    ///
    /// See [`KaolinElement`] for more details on how to create your own elements, and
    /// `kaolin::renderers::embedded::image` for an example implementation.
    pub fn with_element<Element: KaolinElement<Color, CustomData> + 'frame>(
        mut self,
        element: &'frame Element,
    ) -> Self {
        self.frame.push_custom(element, self.color);
        self
    }
}
