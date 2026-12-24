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

    /// ### Grows (or shrinks) the width of the element within the given limit.
    /// Returns the amount of growth/shrinkage actually applied.
    ///
    /// The returned value differs from the input value only if the element was
    /// constrained by its minimum or maximum size.
    fn grow_width(&mut self, limit: Float) -> Float {
        let amount = self.width_constraints.clamped(self.width + limit) - self.width;
        if self.growable_width && amount > 0.0 {
            self.width += amount;
            self.growable_width = amount == limit; // constrained, no more growth possible
            amount
        } else if self.shrinkable && amount < 0.0 {
            self.width += amount;
            self.shrinkable = amount == limit; // constrained, no more shrinking possible
            amount
        } else {
            // no more change possible at all
            self.growable_width = false;
            self.shrinkable = false;
            0.0
        }
    }

    /// ### Grows the height of the element within the given limit.
    /// Returns the amount of growth actually applied.
    ///
    /// The returned value differs from the input value only if the element was
    /// constrained by its maximum size.
    fn grow_height(&mut self, limit: Float) -> Float {
        let amount = self.height_constraints.clamped(self.height + limit) - self.height;
        if self.growable_height && amount > 0.0 {
            self.height += amount;
            self.growable_height = amount == limit; // constrained, no more growth possible
            amount
        } else {
            self.growable_height = false;
            0.0
        }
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
