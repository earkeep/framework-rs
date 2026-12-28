# Third-party material

What is in this repository and was not written for it. Libraries that Cargo downloads keep their own licences; `cargo tree` lists them.

## Lucide icons

Icons in `crates/earkeep-framework-gallery`, `crates/earkeep-framework-kit`, `crates/earkeep-framework-apple` and the examples are from [Lucide](https://lucide.dev) or drawn after it. It is under the ISC licence:

> Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2022.
>
> Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.
>
> THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

## Values of design systems

- `earkeep-framework-material` uses colours, sizes, shapes, type and motion that Google publishes as the tokens of Material Design 3 in [material-web](https://github.com/material-components/material-web) and in [Compose Material 3](https://github.com/androidx/androidx/tree/androidx-main/compose/material3) (both Apache-2.0). The `hct` module of `earkeep-framework-style`, which its `scheme` module uses, is an implementation in Rust of the HCT colour space and the tonal palettes of [material-color-utilities](https://github.com/material-foundation/material-color-utilities) (Apache-2.0). The shapes of its loading indicator are the vertices of `MaterialShapes.kt` in Compose Material 3, rounded as `RoundedPolygon.kt` of [androidx graphics-shapes](https://github.com/androidx/androidx/tree/androidx-main/graphics/graphics-shapes) does (both Apache-2.0, Copyright The Android Open Source Project).
- `earkeep-framework-fluent` uses colours and sizes that Microsoft publishes in [WinUI](https://github.com/microsoft/microsoft-ui-xaml) (MIT, Copyright (c) Microsoft Corporation).
- `earkeep-framework-apple` uses values chosen to look at home on macOS. It has no code, fonts, icons or images of Apple.

The text of Apache-2.0, for what is from Google and The Android Open Source Project above, is in [`THIRD-PARTY-APACHE-2.0.txt`](THIRD-PARTY-APACHE-2.0.txt). This project itself is under MIT only.

No kit contains a font or an icon of the company whose platform it follows. Apple, macOS, Google, Material Design, Microsoft, Windows and Fluent are names of their owners, who have nothing to do with this project and do not endorse it.

## Benchmarks

`benchmarks/with-slint` links Slint, which is under the GPL, a royalty-free licence or a commercial one, by choice. The programs in `benchmarks` are for measuring and are not published.
