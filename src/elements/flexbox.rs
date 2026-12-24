//! Layout logic of the flex containers.
//!
//! Every function here works on a single container, given the slice with all of its
//! descendants. There is no recursion: [`Frame::layout`](crate::kaolin::frame::Frame::layout)
//! is responsible for calling them on each container, in the right order.

use crate::{
    commands::RectangleBorder,
    elements::{Node, children, children_mut},
    style::{
        DefaultColors, FlexStyle, KaolinColor,
        layout::{Alignment, Direction, Justification, Layout},
        padding::Padding,
    },
    utils::floats::Float,
};

/// The part of a [`FlexStyle`] which is still needed after the node has been created.
pub(crate) struct FlexBox<Color>
where
    Color: KaolinColor,
{
    pub background_color: Color,
    pub corner_radius: Float,
    pub border: RectangleBorder<Color>,
    layout: Layout,
    padding: Padding,
}

impl<Color> FlexBox<Color>
where
    Color: KaolinColor,
{
    pub fn new(style: &FlexStyle<Color>, default_colors: &DefaultColors<Color>) -> Self {
        FlexBox {
            background_color: style.background_color.unwrap_or(default_colors.background),
            corner_radius: style.corner_radius,
            border: RectangleBorder {
                width: style.border.width,
                color: style.border.color.unwrap_or(default_colors.foreground),
            },
            layout: style.layout,
            padding: style.padding,
        }
    }
}

/// There's nothing left to distribute when it's less than this, in pixels. Same as Clay.
///
/// Without it a container that fits its text perfectly could end up being slightly smaller
/// than it because of rounding, which would make the text wrap.
const EPSILON: Float = 0.01;

/// The two smallest distinct values, or `Float::MAX` if there aren't enough.
fn two_smallest(values: impl Iterator<Item = Float>) -> (Float, Float) {
    values.fold((Float::MAX, Float::MAX), |(first, second), value| {
        if value < first {
            (value, first)
        } else if value < second && value > first {
            (first, value)
        } else {
            (first, second)
        }
    })
}

/// The two biggest distinct values, or `0.0` if there aren't enough.
fn two_biggest(values: impl Iterator<Item = Float>) -> (Float, Float) {
    values.fold((0.0, 0.0), |(first, second), value| {
        if value > first {
            (value, first)
        } else if value > second && value < first {
            (first, value)
        } else {
            (first, second)
        }
    })
}

impl<Color> FlexBox<Color>
where
    Color: KaolinColor,
{
    fn is_horizontal(&self) -> bool {
        self.layout.direction.is_horizontal()
    }

    fn switch_axis<T>(&self, (a, b): (T, T)) -> (T, T) {
        if self.is_horizontal() { (a, b) } else { (b, a) }
    }

    fn cumulative_gaps<CustomData>(&self, nodes: &[Node<Color, CustomData>]) -> Float {
        children(nodes).count().saturating_sub(1) as Float * self.layout.gap
    }

    /// The width needed to contain all the children.
    pub fn fit_width<CustomData>(&self, nodes: &[Node<Color, CustomData>]) -> Float {
        let widths = children(nodes).map(|c| c.width);
        match self.layout.direction {
            Direction::LeftToRight | Direction::RightToLeft => {
                widths.sum::<Float>() + self.padding.x() + self.cumulative_gaps(nodes)
            }
            Direction::TopToBottom | Direction::BottomToTop => {
                widths.fold(0.0, Float::max) + self.padding.x()
            }
        }
    }

    /// The height needed to contain all the children.
    pub fn fit_height<CustomData>(&self, nodes: &[Node<Color, CustomData>]) -> Float {
        let heights = children(nodes).map(|c| c.height);
        match self.layout.direction {
            Direction::LeftToRight | Direction::RightToLeft => {
                heights.fold(0.0, Float::max) + self.padding.y()
            }
            Direction::TopToBottom | Direction::BottomToTop => {
                heights.sum::<Float>() + self.cumulative_gaps(nodes) + self.padding.y()
            }
        }
    }

    /// Grows (or shrinks) the width of the children to fill the container.
    pub fn grow_children_width<CustomData>(
        &self,
        current_width: Float,
        nodes: &mut [Node<Color, CustomData>],
    ) {
        if !self.is_horizontal() {
            // in the cross axis each child has its own space
            let available = current_width - self.padding.x();
            for child in children_mut(nodes) {
                if child.growable_width && child.width < available {
                    child.grow_width(available);
                } else if child.shrinkable && child.width > available + EPSILON {
                    child.shrink_width(available);
                }
            }
            return;
        }

        let used: Float = children(nodes).map(|c| c.width).sum();
        let mut remaining = current_width - self.padding.x() - used - self.cumulative_gaps(nodes);

        // the biggest children shrink first, until they are as big as the second biggest
        while remaining < -EPSILON {
            let shrinkable = || children(nodes).filter(|c| c.shrinkable);
            let (biggest, second_biggest) = two_biggest(shrinkable().map(|c| c.width));
            let count = shrinkable().filter(|c| c.width == biggest).count();
            if count == 0 {
                break; // nothing left to shrink
            }

            let target = (biggest + remaining / count as Float).max(second_biggest);
            remaining += children_mut(nodes)
                .filter(|c| c.shrinkable && c.width == biggest)
                .map(|c| c.shrink_width(target))
                .sum::<Float>();
        }

        // the smallest children grow first, until they are as big as the second smallest
        while remaining > EPSILON {
            // a factor of zero means that it doesn't want any space
            let can_grow =
                |c: &Node<_, _>| c.growable_width && c.width_constraints.grow_factor > 0.0;
            let growable = || children(nodes).filter(|c| can_grow(c));
            let (smallest, second_smallest) = two_smallest(growable().map(|c| c.width));
            let total_factor: Float = growable()
                .filter(|c| c.width == smallest)
                .map(|c| c.width_constraints.grow_factor)
                .sum();
            if total_factor <= 0.0 {
                break; // nothing left to grow
            }

            let share = remaining / total_factor;
            remaining -= children_mut(nodes)
                .filter(|c| can_grow(c) && c.width == smallest)
                .map(|c| {
                    let target = smallest + share * c.width_constraints.grow_factor;
                    c.grow_width(target.min(second_smallest))
                })
                .sum::<Float>();
        }
    }

    /// Grows the height of the children to fill the container. Heights never shrink.
    pub fn grow_children_height<CustomData>(
        &self,
        current_height: Float,
        nodes: &mut [Node<Color, CustomData>],
    ) {
        if self.is_horizontal() {
            // in the cross axis each child has its own space
            let available = current_height - self.padding.y();
            for child in children_mut(nodes) {
                if child.growable_height && child.height < available {
                    child.grow_height(available);
                }
            }
            return;
        }

        let used: Float = children(nodes).map(|c| c.height).sum();
        let mut remaining = current_height - self.padding.y() - used - self.cumulative_gaps(nodes);

        while remaining > EPSILON {
            let can_grow =
                |c: &Node<_, _>| c.growable_height && c.height_constraints.grow_factor > 0.0;
            let growable = || children(nodes).filter(|c| can_grow(c));
            let (smallest, second_smallest) = two_smallest(growable().map(|c| c.height));
            let total_factor: Float = growable()
                .filter(|c| c.height == smallest)
                .map(|c| c.height_constraints.grow_factor)
                .sum();
            if total_factor <= 0.0 {
                break; // nothing left to grow
            }

            let share = remaining / total_factor;
            remaining -= children_mut(nodes)
                .filter(|c| can_grow(c) && c.height == smallest)
                .map(|c| {
                    let target = smallest + share * c.height_constraints.grow_factor;
                    c.grow_height(target.min(second_smallest))
                })
                .sum::<Float>();
        }
    }

    /// Positions the children within the container.
    /// Called after all sizing calculations are complete.
    pub fn position_children<CustomData>(
        &self,
        (left, top): (Float, Float),
        (width, height): (Float, Float),
        nodes: &mut [Node<Color, CustomData>],
    ) {
        let (right, bottom) = (left + width, top + height);
        let (tot_main_dimension, tot_cross_dimension) =
            self.switch_axis((right - left, bottom - top));

        // cumulative padding in both dimensions
        let (main_pad, cross_pad) = self.switch_axis((self.padding.x(), self.padding.y()));

        let n_gaps = children(nodes).count().saturating_sub(1) as Float;
        // cumulative space occupied by the children in the main axis
        let cum_dimension: Float = children(nodes)
            .map(|c| self.switch_axis((c.width, c.height)).0)
            .sum();

        // total usable empty space in the main axis
        let empty_dimension = tot_main_dimension - cum_dimension - main_pad;

        // the actual distance the elements need to be apart in the main axis
        let gap = match self.layout.justification {
            Justification::SpaceBetween => empty_dimension / n_gaps,
            // half of the gap goes on each side of a child, so the edges only get one half
            Justification::SpaceAround => empty_dimension / (n_gaps + 1.0),
            // the edges get a whole gap
            Justification::SpaceEvenly => empty_dimension / (n_gaps + 2.0),
            _ => 0.0,
        }
        .max(self.layout.gap); // never go below the set gap

        // unused space by the children in the main axis. It's `empty_dimension - gap * n_gaps`, but
        // rounding depends on the order: this one doesn't move the elements of existing layouts
        let leftover_dimension = tot_main_dimension - cum_dimension - gap * n_gaps - main_pad;

        // first drawable point for the children in both dimensions
        let (main_starting_offset, cross_starting_offset) =
            self.switch_axis((left + self.padding.left, top + self.padding.top));

        // last drawable point for the children in both dimensions
        let (main_ending_offset, cross_ending_offset) =
            self.switch_axis((right - self.padding.right, bottom - self.padding.bottom));

        // main axis position
        let mut main_axis = match self.layout.justification {
            Justification::Start | Justification::SpaceBetween => main_starting_offset,
            // what's left goes to the edges. If there isn't enough space, overflow only at the end
            Justification::SpaceAround | Justification::SpaceEvenly => {
                main_starting_offset + leftover_dimension.max(0.0) / 2.0
            }
            // whatever is missing from the total, including right padding
            Justification::End => main_ending_offset - cum_dimension - gap * n_gaps,
            Justification::Center => main_starting_offset + leftover_dimension / 2.0,
        };

        // empty space for each child in the cross dimension
        let usable_cross_dimension = tot_cross_dimension - cross_pad;

        for child in children_mut(nodes) {
            let (main_child_dimension, cross_child_dimension) =
                self.switch_axis((child.width, child.height));

            let cross_axis = match self.layout.alignment {
                Alignment::Start | Alignment::Stretch => cross_starting_offset,
                Alignment::Center => {
                    cross_starting_offset + (usable_cross_dimension - cross_child_dimension) / 2.0
                }
                Alignment::End => cross_ending_offset - cross_child_dimension,
            };
            (child.x, child.y) = self.switch_axis((main_axis, cross_axis));
            main_axis += main_child_dimension + gap;
        }
    }
}
