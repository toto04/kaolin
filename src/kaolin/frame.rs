//! The buffers used to compute a frame, and the layout passes that work on them.

use alloc::{rc::Rc, string::String, vec::Vec};
use core::{cell::RefCell, fmt::Write};

use crate::{
    elements::{
        KaolinElement, Node, NodeKind,
        flexbox::FlexBox,
        text::{self, Content, Line, TextElement},
    },
    style::{
        DefaultColors, FlexStyle, KaolinColor, TextStyle,
        sizing::{PreferredSize, SizingDimensions},
    },
    utils::floats::{Float, PositiveFinite},
};

/// How many elements fit in the buffers of a [`Kaolin`](crate::Kaolin) instance before
/// having to allocate more memory.
///
/// See [`Kaolin::reserve`](crate::Kaolin::reserve).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Capacity {
    /// Number of elements in the layout, of any kind, plus one for the root.
    pub nodes: usize,
    /// Number of lines of text. Only counts text that is split on more than one line.
    pub lines: usize,
    /// Bytes of text created with [`text_fmt`](crate::kaolin::scope::KaolinScope::text_fmt).
    /// Borrowed text is never copied, so it doesn't count.
    pub text_bytes: usize,
}

/// The buffers that are kept allocated between frames.
///
/// These are always empty, so the lifetime and the custom data of the nodes are irrelevant.
struct Storage<Color: KaolinColor> {
    nodes: Vec<Node<'static, Color, ()>>,
    lines: Vec<Line>,
    text: String,
}

/// What is shared between a [`Kaolin`](crate::Kaolin) instance and its frames.
pub(crate) struct Shared<Color: KaolinColor, Measure: ?Sized = MeasureTextFn<Color>> {
    storage: RefCell<Storage<Color>>,
    default_colors: DefaultColors<Color>,
    measure_text: Measure,
}

pub(crate) type MeasureTextFn<Color> = dyn Fn(&str, &TextStyle<Color>) -> (Float, Float);

impl<Color: KaolinColor, Measure> Shared<Color, Measure> {
    pub fn new(default_colors: DefaultColors<Color>, measure_text: Measure) -> Self {
        Shared {
            storage: RefCell::new(Storage {
                nodes: Vec::new(),
                lines: Vec::new(),
                text: String::new(),
            }),
            default_colors,
            measure_text,
        }
    }
}

impl<Color: KaolinColor> Shared<Color> {
    pub fn capacity(&self) -> Capacity {
        let storage = self.storage.borrow();
        Capacity {
            nodes: storage.nodes.capacity(),
            lines: storage.lines.capacity(),
            text_bytes: storage.text.capacity(),
        }
    }

    pub fn reserve(&self, capacity: Capacity) {
        let mut storage = self.storage.borrow_mut();
        storage.nodes.reserve_exact(capacity.nodes);
        storage.lines.reserve_exact(capacity.lines);
        storage.text.reserve_exact(capacity.text_bytes);
    }
}

/// Empties a vector, changing the type of its items while keeping its allocation.
///
/// Reusing the allocation is an optimization of the standard library which applies to
/// types with the same layout. It's not something that is guaranteed, in the worst
/// case we get back a vector with no capacity (`tests/allocations.rs` would notice).
fn recycle<A, B>(mut items: Vec<A>) -> Vec<B> {
    items.clear();
    items.into_iter().map(|_| unreachable!()).collect()
}

/// A frame being built, or ready to be rendered.
///
/// The buffers are taken from the [`Kaolin`](crate::Kaolin) instance when the frame
/// begins, and given back when it's dropped.
pub(crate) struct Frame<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    shared: Rc<Shared<Color>>,
    /// The layout tree, see the documentation of [`crate::elements`].
    pub nodes: Vec<Node<'frame, Color, CustomData>>,
    /// The lines of all the text elements that needed to be split.
    pub lines: Vec<Line>,
    /// The content of all the text elements created with `text_fmt`.
    pub text: String,
}

impl<Color, CustomData> Drop for Frame<'_, Color, CustomData>
where
    Color: KaolinColor,
{
    fn drop(&mut self) {
        let mut storage = self.shared.storage.borrow_mut();
        // the storage could have already been filled again, if more than one frame was alive
        if storage.nodes.capacity() < self.nodes.capacity() {
            storage.nodes = recycle(core::mem::take(&mut self.nodes));
        }
        if storage.lines.capacity() < self.lines.capacity() {
            self.lines.clear();
            storage.lines = core::mem::take(&mut self.lines);
        }
        if storage.text.capacity() < self.text.capacity() {
            self.text.clear();
            storage.text = core::mem::take(&mut self.text);
        }
    }
}

impl<'frame, Color, CustomData> Frame<'frame, Color, CustomData>
where
    Color: KaolinColor,
{
    pub fn new(shared: Rc<Shared<Color>>) -> Self {
        let mut storage = shared.storage.borrow_mut();
        let nodes = recycle(core::mem::take(&mut storage.nodes));
        let lines = core::mem::take(&mut storage.lines);
        let text = core::mem::take(&mut storage.text);
        drop(storage);
        Frame {
            shared,
            nodes,
            lines,
            text,
        }
    }

    pub fn default_colors(&self) -> &DefaultColors<Color> {
        &self.shared.default_colors
    }

    /// Adds a container. All the nodes added before the matching [`Self::close_flex`] are its
    /// descendants. Returns the index of the new node.
    pub fn open_flex(&mut self, style: &FlexStyle<Color>) -> usize {
        self.nodes.push(Node::new(
            NodeKind::Flex(FlexBox::new(style, self.default_colors())),
            (style.sizing.width.into(), style.sizing.height.into()),
        ));
        self.nodes.len() - 1
    }

    /// Closes the container at the given index, fitting its width to the children.
    pub fn close_flex(&mut self, index: usize) {
        if let Some((node, descendants)) = self.nodes[index..].split_first_mut() {
            node.span = descendants.len() as u32 + 1;
            if let NodeKind::Flex(flex) = &node.kind {
                node.width = node.width_constraints.clamped(flex.fit_width(descendants));
            }
        }
    }

    /// Adds a text element. The color of the style must be already resolved.
    pub fn push_text(&mut self, content: Content<'frame>, style: TextStyle<Color>) {
        let measure = |text: &str| (self.shared.measure_text)(text, &style);
        let text = content.resolve(&self.text);

        let (width, height) = text::preferred_size(text, measure);
        let min_width = text::minimum_width(text, measure).min(width);

        let positive = |value| PositiveFinite::new(value).unwrap();
        let mut node = Node::new(
            NodeKind::Text(TextElement {
                content,
                style,
                lines: (0, 0),
            }),
            (
                SizingDimensions {
                    min: positive(min_width),
                    preferred: PreferredSize::Fixed(positive(width)),
                    max: positive(width).into(),
                },
                SizingDimensions {
                    min: positive(height),
                    ..Default::default() // no maximum
                },
            ),
        );
        node.shrinkable = true;
        self.nodes.push(node);
    }

    /// Adds a text element, formatting its content into the text buffer.
    pub fn push_text_fmt(&mut self, content: core::fmt::Arguments, style: TextStyle<Color>) {
        let start = self.text.len() as u32;
        // writing to a string can't fail, unless a faulty `Display` implementation says so.
        // In that case the only sensible thing to do is showing what has been written
        let _ = self.text.write_fmt(content);
        let end = self.text.len() as u32;
        self.push_text(Content::Buffered { start, end }, style);
    }

    pub fn push_custom(
        &mut self,
        element: &'frame (dyn KaolinElement<Color, CustomData> + 'frame),
        inherited_color: Color,
    ) {
        self.nodes.push(Node::new(
            NodeKind::Custom {
                element,
                inherited_color,
            },
            element.get_sizing_dimensions(),
        ));
    }

    /// Computes the final size and position of all the nodes.
    ///
    /// Parents always come before their children in the buffer, so iterating forward
    /// visits the tree top-down, while iterating backwards visits it bottom-up.
    /// This way there's no need for recursion, and the stack usage doesn't depend on
    /// how deep the layout is.
    pub fn layout(&mut self, width: Float, height: Float) {
        self.close_flex(0);
        self.nodes[0].width = width;

        // Top-down: containers distribute their width, then text wraps to the width it got
        for i in 0..self.nodes.len() {
            let Some((node, descendants)) = split_subtree(&mut self.nodes, i) else {
                continue;
            };
            match &mut node.kind {
                NodeKind::Flex(flex) => flex.grow_children_width(node.width, descendants),
                NodeKind::Text(element) => {
                    let content = element.content.resolve(&self.text);
                    // the preferred width is also the maximum
                    if node.width >= node.width_constraints.max && !text::is_multiline(content) {
                        node.height = node.height_constraints.min;
                        continue;
                    }
                    let first_line = self.lines.len() as u32;
                    let measure = |text: &str| (self.shared.measure_text)(text, &element.style);
                    let height = text::wrap(content, node.width, measure, &mut self.lines);
                    element.lines = (first_line, self.lines.len() as u32);
                    node.height = node.height_constraints.clamped(height);
                }
                NodeKind::Custom { element, .. } => {
                    let height = element.fit_height_unbound(node.width);
                    node.height = node.height_constraints.clamped(height);
                }
            }
        }

        // Bottom-up: containers fit the height of their children
        for i in (0..self.nodes.len()).rev() {
            if let Some((node, descendants)) = split_subtree(&mut self.nodes, i)
                && let NodeKind::Flex(flex) = &node.kind
            {
                node.height = node
                    .height_constraints
                    .clamped(flex.fit_height(descendants));
            }
        }
        self.nodes[0].height = height;

        // Top-down: containers distribute their height, then position their children
        for i in 0..self.nodes.len() {
            if let Some((node, descendants)) = split_subtree(&mut self.nodes, i)
                && let NodeKind::Flex(flex) = &node.kind
            {
                flex.grow_children_height(node.height, descendants);
                flex.position_children((node.x, node.y), (node.width, node.height), descendants);
            }
        }
    }
}

type Subtree<'n, 'frame, Color, CustomData> = (
    &'n mut Node<'frame, Color, CustomData>,
    &'n mut [Node<'frame, Color, CustomData>],
);

/// Splits a node from its descendants
fn split_subtree<'n, 'frame, Color: KaolinColor, CustomData>(
    nodes: &'n mut [Node<'frame, Color, CustomData>],
    index: usize,
) -> Option<Subtree<'n, 'frame, Color, CustomData>> {
    let end = index + nodes[index].span as usize;
    nodes[index..end].split_first_mut()
}
