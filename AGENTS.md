# AGENTS.md

Kaolin is a `no_std` immediate-mode layout library for Rust, inspired by Clay. It mainly targets embedded devices: **memory usage comes first**, then speed.

Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) before touching `src/kaolin` or `src/elements`, and [README.md](README.md) for how the public API is used.

## Commands

Stable Rust is enough for everything.

```sh
cargo test                                      # all tests, and the examples in the docs
cargo test --features embedded --tests          # also the embedded renderer
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features embedded -- -D warnings
cargo fmt --all
cargo test --features embedded,float64 --tests  # also with f64
cargo check --example raylib --features raylib  # slow the first time, compiles raylib with cmake
cargo check --lib --features raylib,embedded    # the renderers can be enabled together
cargo build --lib --features embedded --target thumbv7em-none-eabihf   # checks no_std
cargo bench                                     # comparison with Clay, see docs/BENCHMARKS.md
```

CI runs all of these except for the benchmarks, which are only compiled.

Avoid `--all-features`: it enables `float64`, so the default `f32` wouldn't be checked.

## Map

| Path | What |
|---|---|
| `src/kaolin/frame.rs` | The buffers, and the layout passes. The core of the library |
| `src/kaolin/scope.rs` | `KaolinScope`: `styled`, `text`, `text_fmt`, `with_element` |
| `src/elements/` | Nodes, flex container logic, text wrapping, `KaolinElement` trait |
| `src/commands.rs` | Render commands, generated lazily by an iterator |
| `src/style/` | Styles, and sizing macros |
| `src/renderers/` | `embedded` and `raylib`, behind the features with the same name |
| `benches/support/` | Scenarios shared between the benchmark and the tests |
| `tests/common.rs` | `measure_text` (10x20 per character), and `assert_*!` macros for commands |

## Rules

- **No allocations while drawing**, besides growing the three buffers in `Frame`. No `Box`, `String`, `format!`, or temporary `Vec` in anything that runs at each frame. `tests/allocations.rs` checks this
- **Don't make `Node` bigger** unless there's no other way, there's one for each element. If its size changes, update the numbers in the README. To check it on a 32-bit target, use `-Zprint-type-sizes` (nightly) on a crate that calls `draw`
- **No recursion** in the layout passes, embedded stacks are small
- **No `std`** outside of `src/renderers/raylib.rs`, tests, and benchmarks
- **No `unsafe`** in the library
- Use `Float` instead of `f32`, or the `float64` feature will break
- Text is borrowed for `'frame`. If you find yourself needing a copy, look at how `text_fmt` works
- Loops that distribute space must always end, even when rounding makes the amount too small to change anything. `grow_width`, `shrink_width` and `grow_height` mark the node as not growable (or shrinkable) when this happens

## Tests

- Tests are integration tests in `tests/`, one file for each topic. Prefer adding to an existing one
- Use `Float` in the measuring functions, tests also run with `float64`
- Check the actual positions and sizes. Command iteration order is the drawing order, the first one is the outermost container
- `draw` returns something that owns the frame, it needs to be stored before iterating:
  ```rust
  let commands = kaolin.draw::<()>(|k| k.text("Hi", TextStyle::new()));
  let mut commands = commands.iter();
  ```
- `tests/clay_parity.rs` compares the results with Clay. Clay has global state, so all of its checks must stay in a single `#[test]`
- Changes to the layout logic should not change existing layouts, unless that's the point

## Gotchas

- Known limitations are [listed in the README](README.md#known-limitations). They are not regressions, but update the list if you fix one
- `KaolinColor` is implemented for every `Copy + PartialEq + 'static` type, so that colors from other crates can be used. Don't add methods or bounds to it (e.g. `Default`): what Kaolin needs to know about colors is in `DefaultColors`
- `README.md` is also the documentation of the crate: its code blocks are tests, and links must be absolute

## Documentation

Keep it up to date in the same change: `README.md` for users, `docs/ARCHITECTURE.md` for how things work and why, `docs/BENCHMARKS.md` for the results. Update the results only by running `cargo bench` with nothing else running.
