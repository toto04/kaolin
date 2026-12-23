# Benchmarks

Kaolin is compared with [Clay](https://github.com/nicbarker/clay), the C library it's inspired by, through its [Rust bindings](https://docs.rs/clay-layout).

```sh
cargo bench                  # everything, takes about 15 seconds
cargo bench -- menu nested   # only the scenarios whose name contains one of these
```

The output is a Markdown table.

## How it works

Each scenario in `benches/support/scenarios.rs` is defined once, as plain data, and then built with the public API of both libraries. `tests/clay_parity.rs` checks that the resulting layouts are the same, otherwise comparing them wouldn't mean much.

| Scenario | What it looks like |
|---|---|
| `label` | Two centered lines of text, on a 128x64 display |
| `dashboard` | Header, four values, and footer. A typical screen of an embedded device |
| `menu` | A list with 20 items |
| `wrapping` | Short texts, some of which need to wrap |
| `paragraph` | Three long texts, on 5 lines each |
| `nested` | 32 containers, one inside of the other |
| `table` | 500 rows with 5 cells each. Way more than what fits on a screen |

And these are the columns:

- **peak heap**: the most memory used at any time, from the creation of the instance to the end of the first frame
- **retained heap**: what is still allocated between a frame and the next
- **allocs/frame**: allocations made by each frame, after the first one
- **text measured/frame**: how many bytes of text are passed to the function that measures it. It's worth keeping an eye on this, as measuring text is really fast in the benchmark but not with a real font
- **time/frame**: median of 41 samples, including the iteration over the render commands but not the actual rendering

Both libraries are measured with two configurations:

- **Kaolin**: buffers grow on their own, while **Kaolin (reserved)** calls `Kaolin::reserve` at the beginning
- **Clay (default)**: room for 8192 elements, while **Clay (minimum)** has its limits set to what the scenario needs. This is what you would do on an embedded device

## Results

On an Apple silicon Mac (64-bit). Memory is always the same for a given architecture, times are only meaningful when compared with each other. On 32-bit devices pointers are smaller, so both use a bit less memory.

### Peak heap (bytes)

| Scenario | Nodes | Kaolin (reserved) | Kaolin | Clay (minimum) | Clay (default) |
|---|--:|--:|--:|--:|--:|
| label | 3 | 480 | 480 | 10,319 | 6,133,256 |
| dashboard | 23 | 2,400 | 4,704 | 24,227 | 6,133,256 |
| menu | 61 | 6,048 | 9,312 | 52,809 | 6,133,256 |
| wrapping | 10 | 1,308 | 2,400 | 17,817 | 6,133,256 |
| paragraph | 4 | 768 | 1,248 | 21,404 | 6,133,256 |
| nested | 65 | 6,432 | 18,528 | 54,413 | 6,133,256 |
| table | 5501 | 528,288 | 1,179,744 | 3,952,713 | 6,133,256 |

After the first frame neither of them allocates anything.

### Time per frame

| Scenario | Kaolin (µs) | Clay (µs) | Text measured by Kaolin (bytes) | Text measured by Clay (bytes) |
|---|--:|--:|--:|--:|
| label | 0.21 | 0.38 | 37 | 0 |
| dashboard | 1.37 | 2.66 | 157 | 0 |
| menu | 3.80 | 6.65 | 680 | 0 |
| wrapping | 1.54 | 1.33 | 475 | 2 |
| paragraph | 9.89 | 0.94 | 4,605 | 3 |
| nested | 3.48 | 6.67 | 72 | 0 |
| table | 306.54 | 958.30 | 23,900 | 0 |

Kaolin is about twice as fast when there are a lot of containers, but **Clay is a lot faster with long texts** (about 10 times in `paragraph`). It caches the width of each word, so it doesn't have to measure anything after the first frame. Kaolin doesn't, in exchange for needing a lot less memory. If your application has a lot of text that wraps, make sure that the function to measure it is fast.

### Compared to version 0.1.15

Before switching to a flat tree and to borrowed text, each element had its own allocations, and so did each line of text.

| Scenario | Peak heap before | Now | Allocs/frame before | Now | Time before (µs) | Now (µs) |
|---|--:|--:|--:|--:|--:|--:|
| label | 1,360 | 480 | 18 | 0 | 1.00 | 0.21 |
| dashboard | 6,509 | 4,704 | 106 | 0 | 6.15 | 1.38 |
| menu | 16,914 | 9,312 | 251 | 0 | 16.23 | 3.84 |
| wrapping | 3,627 | 2,400 | 50 | 0 | 4.08 | 1.54 |
| paragraph | 2,399 | 1,248 | 38 | 0 | 11.55 | 9.92 |
| nested | 21,704 | 18,528 | 297 | 0 | 26.70 | 3.59 |
| table | 1,757,811 | 1,179,744 | 25,015 | 0 | 1390.93 | 305.60 |

These are without reserving memory. Note that the old version freed everything between frames, now it's kept for the next one.

## Differences with Clay

Things that are supported by both but don't give the same result:

- When checking if a word fits on a line, Clay also counts the space after it. Kaolin can fit slightly more text
- Clay shrinks both widths and heights, Kaolin only widths
- Clay containers never become smaller than their content, unless they are meant to scroll
- Kaolin can leave up to a pixel of horizontal space unused, or overflow by the same amount

## Adding a scenario

Add a function to `benches/support/scenarios.rs`, and call it from `all()`. The benchmark, the comparison with Clay, and the test on allocations will all pick it up. When Clay crashes with a capacity error, `Limits::minimum_for` is probably too strict for what you are doing.
