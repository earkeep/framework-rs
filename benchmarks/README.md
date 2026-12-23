# Rendering benchmarks

Six Rust GUI frameworks draw the same two pages. What is timed is a frame: from the change to the GPU having finished the picture.

![Time per frame](chart.svg)

<!-- results -->
### CPU time per frame

Milliseconds, less is better. The best of each line is bold.

| | earkeep 0.1.0 | egui 0.38.1 | gpui 0.3.0 | iced 0.14.0 | masonry 0.5.0 | slint 1.19.1 |
|---|---:|---:|---:|---:|---:|---:|
| One label of 400 changes | **0.30** | 0.58 | 0.72 | 0.40 | 0.78 | 2.66 |
| All 400 labels change | 1.54 | **1.11** | 2.20 | 1.41 | 4.24 | 3.96 |
| The window gets another width | 1.02 | 2.13 | 0.94 | **0.47** | 0.98 | 3.47 |
| A list of 1000 rows scrolls | 0.43 | **0.09** | 0.23 | 0.69 | 10.1 | 0.35 |
| The first picture | 34 | **4.00** | 52 | 14.5 | 52 | 17.3 |

### Until the GPU has finished

Milliseconds, less is better. The best of each line is bold.

| | earkeep 0.1.0 | egui 0.38.1 | gpui 0.3.0 | iced 0.14.0 | masonry 0.5.0 | slint 1.19.1 |
|---|---:|---:|---:|---:|---:|---:|
| One label of 400 changes | **1.12** | 1.30 | 1.23 | 3.41 | 2.12 | 4.41 |
| All 400 labels change | 2.61 | **1.87** | 3.76 | 4.34 | 5.94 | 5.69 |
| The window gets another width | 2.06 | 5.87 | **1.79** | 3.50 | 2.69 | 7.39 |
| A list of 1000 rows scrolls | 1.39 | **0.56** | 0.91 | 2.20 | 13.7 | 0.81 |
| The first picture | 40 | **11.0** | 56 | 22 | 68 | 27 |

3 rounds of 600 frames each; the numbers are the median round's median frame. Measured on Apple M4, 16 GB, macOS 26.7.3, rustc 1.100.0, 2026-12-23.
<!-- end of results -->

## What is drawn

- **Grid:** 400 cells in 20 lines that share the width, each with a background, a border, round corners and a label.
- **List:** 1000 rows in a scrolling box, each with a round mark, three texts and a line below. 23 are in sight.

1200 by 800 points at twice the pixels, in Arial. `picture` saves what each program draws; they were compared by eye before timing. They differ in how they smooth letters and in the scroll bar.

## How it is timed

Each program draws into a texture (gpui: into its own offscreen target), so neither a window nor the screen's 60 or 120 Hz is in the way. A frame starts when the one before is finished.

- **CPU time** ends when the work is handed to the GPU. It decides how much battery and how many milliseconds are left for the app.
- **Until the GPU has finished** adds the GPU's part.
- **The first picture** includes making the renderer, compiling shaders and finding fonts, but not opening the GPU. It is the median of five starts, after one that does not count: with files that are still on the disk it takes longer. earkeep took 265 ms then, most of it for the fonts of the system.

`run.sh` takes turns in several rounds, and waits while the computer is busy with something else.

## How each is written

As its documentation recommends, and where there is a choice, the faster way.

| | Drawn with | The list |
| --- | --- | --- |
| earkeep | its renderer on wgpu | all rows exist |
| egui | egui-wgpu | `show_rows`: only rows in sight |
| gpui | its Metal renderer | `uniform_list`: only rows in sight |
| iced | iced_wgpu | `scrollable`: all rows exist |
| masonry | Vello, on wgpu | `Portal`: all rows exist |
| slint | FemtoVG on wgpu | `ListView`: only rows in sight |

## What the numbers do not tell

- The rounds do not always agree. Many lines stay within a tenth, but single rounds were off by much more: changing the width took earkeep 2.1, 2.1 and 3.8 ms, and one label took iced 1.7, 3.4 and 4.0 ms. The tables show the median round. Read small gaps as a tie; `results/raw.jsonl` has every round.
- They come from one computer with one GPU and one system. On another, the order may differ.
- We wrote all six programs and know one of the frameworks best. If yours is held wrong here, please send a correction.
- egui, iced and gpui build the page again for each frame, by design. That costs the same whether one label changes or none, and an app may split its page to avoid some of it. earkeep, Masonry and Slint keep the page and change it.
- Slint can also draw with Skia, and Masonry with other backends; those were not tried. gpui measures with shaders compiled at start, which makes its first picture slower than in a released app.
- gpui gets a narrower page and not a narrower window, because its headless window cannot be dragged.
- Drawing is one part of a framework. Memory, input delay, text quality, accessibility and pleasure of use are not here.
- Dioxus, Tauri and others that draw in a web view have no such picture to time, and Xilem draws with Masonry.

## Run it

```sh
./run.sh                    # all of them, three rounds
ROUNDS=1 ./run.sh earkeep   # one of them, once
python3 report.py           # results/raw.jsonl into this file and the chart
target/release/with-egui picture /tmp/egui
```

Each program is a workspace of its own with its own `Cargo.lock`, because some of the frameworks pin versions that others cannot use. The first build takes several minutes and about 7 GB.
