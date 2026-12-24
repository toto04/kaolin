# Architecture

How Kaolin turns closures into rectangles, and why it's done this way. For how to *use* the library see the [README](../README.md).

## Overview

```text
 Kaolin::draw(closure)
   │  takes the buffers from the previous frame
   ▼
 KaolinScope ── styled / text / text_fmt / with_element ──► pushes nodes to the Frame
   │
   ▼
 Frame::layout ── three passes over the nodes
   │
   ▼
 RenderCommands ── iter() generates the commands on the fly ──► renderer
   │
   ▼  drop: the buffers go back to Kaolin
```

| Where | What |
|---|---|
| `src/kaolin/mod.rs` | `Kaolin`, the entry point |
| `src/kaolin/scope.rs` | `KaolinScope`, the API used to declare the layout |
| `src/kaolin/frame.rs` | `Frame`, with the buffers and the passes. **Start from here** |
| `src/elements/mod.rs` | `Node`, and how to walk the tree |
| `src/elements/flexbox.rs` | How a container sizes and positions its children |
| `src/elements/text.rs` | Text measuring and wrapping |
| `src/elements/traits.rs` | `KaolinElement`, for custom elements |
| `src/commands.rs` | `RenderCommand`, and the iterator that creates them |
| `src/style/` | Everything the user can set, and the `sizing!`, `fit!`, `fixed!`, `grow!` macros |
| `src/renderers/` | Implementations for `embedded-graphics` and Raylib |

## The tree is a `Vec`

A frame has only three buffers:

- `nodes: Vec<Node>`, the elements
- `lines: Vec<Line>`, the lines of the text that didn't fit on a single one
- `text: String`, the content of the elements created with `text_fmt`

Nodes are stored in the order they are declared, which is a pre-order visit of the tree. Each one has a `span`: how many nodes there are in its subtree, including itself.

```text
root ─┬─ A ─┬─ a1        index  0     1  2   3   4
      │     └─ a2        node   root  A  a1  a2  B
      └─ B               span   5     3  1   1   1
```

This is enough to do everything:

- the descendants of `i` are the slice `nodes[i + 1..i + span]`
- its children are found by starting from `i + 1`, and skipping `span` nodes at a time
- parents always come before their children. Iterating forward is a top-down visit, and backward is a bottom-up one, so **no pass is recursive**. The stack usage of the layout doesn't depend on how deep the tree is
- the order of the nodes is also the order they have to be drawn in

A node also has its style, its size constraints, and its final size and position. `Node` is the type whose size matters the most: every byte is multiplied by the number of elements on the screen.

## Layout passes

1. **While declaring**: when a container is closed all of its children are known, so it can fit its width to them (`close_flex`). Text is measured as soon as it's added, both as a whole (preferred width) and word by word (minimum width).
2. **Top-down** (`layout`, first loop): each container distributes its width among the children, making them grow or shrink. When a text is reached its width is final, so it gets wrapped and its height is known.
3. **Bottom-up** (second loop): each container fits its height to its children.
4. **Top-down** (third loop): each container distributes its height, then positions the children.

Widths are done before heights because of text: how tall it is depends on how wide it is.

Growing and shrinking work like in Clay: the smallest child grows until it's as big as the second smallest, then they grow together, and so on. Shrinking is the opposite, starting from the biggest. A child stops when it reaches one of its limits. When children have different factors, what's left is split proportionally among the smallest ones, but none of them gets past the second smallest in a single step.

Children are always given the exact size they have to reach, not how much they should change: this way the ones that become equal are *exactly* equal, and can be compared without a tolerance even with `f32`. Each step uses all of the space, reaches another size, or stops a child, so there are only a few of them.

Sizes are considered done when there's less than 0.01 pixels left to distribute, like in Clay. For widths, this is also how much a text can overflow before being shrunk: rounding errors would otherwise make it wrap in a container that was sized to fit it.

## Text and lifetimes

`KaolinScope<'frame, ...>` and everything it contains can borrow from the user for `'frame`, which is chosen by whoever calls `draw`. So `text` can store a `&'frame str`, and `Line` only has offsets in it. Text on a single line, which is the most common case, doesn't even need a `Line`.

`RenderCommands` owns the frame, and [`iter`](../src/commands.rs) borrows from it. This is why commands are *not* returned by an iterator that owns everything: text created with `text_fmt` lives in the frame, and an iterator can't give out references to itself. The alternatives are a self-referencing struct, or a `String` for each line. Kaolin used to have both.

## Reusing the memory

`Kaolin` and its frames share an `Rc<Shared>`, which has the function to measure text and the buffers that are not in use. `Frame::new` takes the buffers, and `Drop for Frame` gives them back. This also covers layouts that are never rendered, and panics.

There's a catch: nodes contain references that are only valid for `'frame`, so a `Vec<Node<'frame, ..>>` can't be stored in `Kaolin`. The `recycle` function takes an *empty* vector and changes the type of its items with `into_iter().map(..).collect()`, which is safe and optimized by the standard library to reuse the same allocation. It's not something that's guaranteed to happen, if it ever stops working the layout would still be right, but `tests/allocations.rs` would fail.

If more than one frame is alive at the same time, the second one allocates its own buffers. The biggest ones are kept.

## Decisions and trade-offs

- **Text is not cached.** Clay remembers the width of each word between frames, so it's faster with long paragraphs. This takes a lot of memory, and needs a hash of each text to know when it changes. Kaolin measures the text again at each frame. See the [benchmarks](BENCHMARKS.md#results).
- **Lines are measured as a whole** when wrapping, instead of adding the width of each word. It takes more time, but it's correct with any font (kerning, or fonts where only the visible part is measured like `u8g2`).
- **`u32` for indices**, even though `u16` would be enough for a small display. It wouldn't make nodes any smaller, because of the alignment.
- **`&dyn` only for custom elements.** Containers and text are variants of an enum, so there's nothing to box.
- **Heights never shrink.** Differently from Clay, content that is too tall overflows.
