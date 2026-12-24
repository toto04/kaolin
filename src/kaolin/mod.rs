//! # Kaolin Layout
//!
//! This module contains the logic for the layout computation.
//!
//! ## Layout calculations order:
//! 1. ***Fit the width*** --> while the tree is being declared, when each container is closed
//! 2. ***Grow & shrink the width*** --> top-down, when the whole tree has been declared
//! 3. ***Wrap the text*** --> same pass as step 2, as soon as the width of the text is final
//! 4. ***Fit the height*** --> bottom-up, now that the height of the text is known
//! 5. ***Grow the height*** --> top-down
//! 6. ***Position and align all elements*** --> same pass as step 5
//!
//! Render commands are then generated on the fly, while iterating over [`RenderCommands`].
//!
//! ## Memory
//!
//! Everything about a frame is stored in three buffers: one for the elements, one for the lines
//! of wrapped text, and one for the text created with [`text_fmt`](scope::KaolinScope::text_fmt).
//! [`Kaolin`] keeps them allocated between frames, so once they are big enough drawing
//! doesn't touch the heap at all. See [`Kaolin::reserve`] to also avoid growing them.

use alloc::rc::Rc;

use crate::{
    commands::RenderCommands,
    style::{FlexStyle, KaolinColor, TextStyle},
    utils::floats::Float,
};

pub(crate) mod frame;
pub mod scope;

pub use frame::Capacity;
use frame::{Frame, Shared};
use scope::KaolinScope;

/// The entry point of the library, computes layouts for a window of a given size.
///
/// This is usually created and owned by a [renderer](crate::renderers).
///
/// ```
/// use kaolin::{Kaolin, commands::RenderCommand, style::{KaolinColor, TextStyle}, utils::floats::Float};
///
/// #[derive(Debug, Default, Clone, Copy, PartialEq)]
/// struct Mono(bool);
/// impl KaolinColor for Mono {}
///
/// // a monospaced font, 6x10 pixels
/// let kaolin = Kaolin::new((128, 64), |text: &str, _: &TextStyle<Mono>| {
///     (text.len() as Float * 6.0, 10.0)
/// });
///
/// let name = String::from("Kaolin");
/// let commands = kaolin.draw::<()>(|k| k.text(&name, TextStyle::new()));
///
/// for command in &commands {
///     match command {
///         RenderCommand::DrawText { text, x, y, .. } => {
///             assert_eq!((text, x, y), ("Kaolin", 0.0, 0.0))
///         }
///         _ => unreachable!("there's only text"),
///     }
/// }
/// ```
pub struct Kaolin<Color>
where
    Color: KaolinColor,
{
    width: Float,
    height: Float,
    shared: Rc<Shared<Color>>,
}

impl<Color> Kaolin<Color>
where
    Color: KaolinColor,
{
    /// Creates a new instance of Kaolin with the specified window dimensions and text measurement function.
    ///
    /// The function should return the `(width, height)` of a single line of text.
    pub fn new(
        window_dimensions: (i32, i32),
        measure_text: impl Fn(&str, &TextStyle<Color>) -> (Float, Float) + 'static,
    ) -> Self {
        let (width, height) = window_dimensions;
        Kaolin {
            width: width as Float,
            height: height as Float,
            shared: Rc::new(Shared::new(measure_text)),
        }
    }

    /// Computes the layout defined by the given function.
    ///
    /// Everything that is borrowed inside of the function (strings, custom elements) needs to
    /// outlive the returned commands, which means it has to be created before calling this.
    pub fn draw<'frame, CustomData: 'frame>(
        &self,
        drawing_fn: impl FnOnce(
            KaolinScope<'frame, Color, CustomData>,
        ) -> KaolinScope<'frame, Color, CustomData>,
    ) -> RenderCommands<'frame, Color, CustomData> {
        let mut frame = Frame::new(self.shared.clone());
        frame.open_flex(&FlexStyle::default()); // the root, which represents the window

        let mut frame = drawing_fn(KaolinScope::new(frame)).conclude();
        frame.layout(self.width, self.height);
        RenderCommands::new(frame)
    }

    /// How much can currently be drawn without allocating more memory.
    ///
    /// The buffers are never shrunk. Calling this after having drawn everything the application
    /// is able to show gives an upper bound of the values to pass to [`Self::reserve`].
    pub fn capacity(&self) -> Capacity {
        self.shared.capacity()
    }

    /// Allocates enough memory for layouts of the given size.
    ///
    /// Buffers grow on their own if needed, but they do so by allocating a new bigger one
    /// before freeing the old one. On devices with little memory it's better to call this once at
    /// the start of the program, so that there's only one allocation of the right size.
    ///
    /// ```
    /// # use kaolin::{Kaolin, kaolin::Capacity, style::{KaolinColor, TextStyle}};
    /// # #[derive(Debug, Default, Clone, Copy, PartialEq)]
    /// # struct Mono(bool);
    /// # impl KaolinColor for Mono {}
    /// # let kaolin = Kaolin::new((128, 64), |_: &str, _: &TextStyle<Mono>| (0.0, 0.0));
    /// kaolin.reserve(Capacity { nodes: 32, lines: 8, text_bytes: 64 });
    /// assert_eq!(kaolin.capacity(), Capacity { nodes: 32, lines: 8, text_bytes: 64 });
    /// ```
    pub fn reserve(&self, capacity: Capacity) {
        self.shared.reserve(capacity);
    }
}
