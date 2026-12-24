//! Internal representation of the layout elements.
//!
//! The whole tree is stored in a single `Vec<Node>`, in the order the elements are
//! declared (pre-order). Each node knows how many nodes its subtree spans, which is all
//! that's needed to walk the children of a container:
//!
//! ```text
//! root ─┬─ A ─┬─ a1        index  0     1  2   3   4
//!       │     └─ a2        node   root  A  a1  a2  B
//!       └─ B               span   5     3  1   1   1
//! ```

pub(crate) mod flexbox;
pub(crate) mod text;
mod traits;
pub use traits::*;

use crate::{
    style::{
        KaolinColor,
        sizing::{PreferredSize, SizingDimensions},
    },
    utils::floats::Float,
};
use flexbox::FlexBox;
use text::TextElement;

/// Sizing constraints for one axis, resolved from [`SizingDimensions`] to be as small as possible.
#[derive(Clone, Copy)]
pub(crate) struct AxisConstraints {
    pub min: Float,
    pub max: Float,
    pub grow_factor: Float,
}

impl AxisConstraints {
    /// The value clamped between min and max. `NaN` defaults to min.
    pub fn clamped(&self, value: Float) -> Float {
        if value.is_nan() {
            return self.min;
        }
        value.clamp(self.min, self.max)
    }
}

impl From<&SizingDimensions> for AxisConstraints {
    fn from(sizing: &SizingDimensions) -> Self {
        AxisConstraints {
            min: sizing.min(),
            max: sizing.max(),
            grow_factor: sizing.get_grow_factor(),
        }
    }
}

pub(crate) enum NodeKind<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    Flex(FlexBox<Color>),
    Text(TextElement<'frame, Color>),
    Custom {
        element: &'frame (dyn KaolinElement<Color, CustomData> + 'frame),
        inherited_color: Color,
    },
}

/// A node in the layout tree
///
/// There is one of these for each element on the screen: its size is what matters the
/// most for memory usage, think twice before adding fields.
pub(crate) struct Node<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    pub kind: NodeKind<'frame, Color, CustomData>,
    pub width_constraints: AxisConstraints,
    pub height_constraints: AxisConstraints,
    pub width: Float,
    pub height: Float,
    pub x: Float,
    pub y: Float,
    /// Number of nodes in the subtree, including this one.
    pub span: u32,
    pub growable_width: bool,
    pub growable_height: bool,
    pub shrinkable: bool,
}

impl<'frame, Color, CustomData> Node<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    pub fn new(
        kind: NodeKind<'frame, Color, CustomData>,
        (width, height): (SizingDimensions, SizingDimensions),
    ) -> Self {
        let starting_size = |sizing: &SizingDimensions| match sizing.preferred {
            PreferredSize::Fixed(size) => size.into(),
            PreferredSize::Grow(_) => sizing.min(),
        };
        Node {
            kind,
            width_constraints: (&width).into(),
            height_constraints: (&height).into(),
            width: starting_size(&width),
            height: starting_size(&height),
            x: 0.0,
            y: 0.0,
            span: 1,
            growable_width: width.is_growable(),
            growable_height: height.is_growable(),
            shrinkable: width.is_shrinkable(),
        }
    }

    /// ### Grows the width of the element up to the target, or to its maximum.
    /// Returns the amount of growth actually applied.
    ///
    /// The element is marked as not growable when it reaches its maximum, or when the target
    /// is too close to make any difference. This guarantees that distributing space ends.
    fn grow_width(&mut self, target: Float) -> Float {
        let previous = self.width;
        self.width = self.width_constraints.clamped(target).max(previous);
        self.growable_width = self.width > previous && self.width < self.width_constraints.max;
        self.width - previous
    }

    /// ### Shrinks the width of the element down to the target, or to its minimum.
    /// Returns the amount of shrinkage actually applied, as a positive number.
    ///
    /// Same as [`Self::grow_width`], but in the other direction.
    fn shrink_width(&mut self, target: Float) -> Float {
        let previous = self.width;
        self.width = self.width_constraints.clamped(target).min(previous);
        self.shrinkable = self.width < previous && self.width > self.width_constraints.min;
        previous - self.width
    }

    /// ### Grows the height of the element up to the target, or to its maximum.
    /// Returns the amount of growth actually applied.
    ///
    /// Same as [`Self::grow_width`], but for the height.
    fn grow_height(&mut self, target: Float) -> Float {
        let previous = self.height;
        self.height = self.height_constraints.clamped(target).max(previous);
        self.growable_height = self.height > previous && self.height < self.height_constraints.max;
        self.height - previous
    }
}

/// Iterates over the direct children of a container, given the slice with all of its descendants.
pub(crate) fn children<'n, 'frame, Color: KaolinColor, CustomData>(
    mut descendants: &'n [Node<'frame, Color, CustomData>],
) -> impl Iterator<Item = &'n Node<'frame, Color, CustomData>> {
    core::iter::from_fn(move || {
        let child = descendants.first()?;
        descendants = &descendants[child.span as usize..];
        Some(child)
    })
}

/// Same as [`children`], but mutable.
pub(crate) fn children_mut<'n, 'frame, Color: KaolinColor, CustomData>(
    mut descendants: &'n mut [Node<'frame, Color, CustomData>],
) -> impl Iterator<Item = &'n mut Node<'frame, Color, CustomData>> {
    core::iter::from_fn(move || {
        let span = descendants.first()?.span as usize;
        let (subtree, siblings) = core::mem::take(&mut descendants).split_at_mut(span);
        descendants = siblings;
        subtree.first_mut()
    })
}
