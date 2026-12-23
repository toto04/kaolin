//! ## Renderers
//! the things that get the commands and draw stuff on the screen.

use crate::{kaolin::scope::KaolinScope, style::KaolinColor};

/// ### Renderer Trait
/// A renderer is responsible for taking a layout tree defined using Kaolin,
/// and converting it into actual drawing commands for a specific graphics backend.
/// This trait defines the interface that all renderers must implement.
pub trait KaolinRenderer<'frame, Color, CustomData: 'frame>
where
    Color: KaolinColor,
{
    /// Draw the layout defined in the provided closure onto the target.
    /// The closure receives a `KaolinScope` which can be used to define the layout
    /// and add elements to it.
    /// The renderer should pass the closure to [`Kaolin::draw`](crate::Kaolin::draw), and
    /// iterate over the returned commands to draw them.
    fn draw(
        &mut self,
        draw_fn: impl FnOnce(
            KaolinScope<'frame, Color, CustomData>,
        ) -> KaolinScope<'frame, Color, CustomData>,
    );
}

#[cfg(feature = "raylib")]
pub mod raylib;

#[cfg(not(feature = "raylib"))]
#[cfg(feature = "embedded")]
pub mod embedded;
