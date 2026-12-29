# Third-party material

What is in this repository and was not written for it. Libraries that Cargo downloads keep their own licences; `cargo tree` lists them.

## Lucide icons

Icons in `crates/earkeep-framework-gallery`, `crates/earkeep-framework-kit`, `crates/earkeep-framework-apple`, `crates/earkeep-framework-shadcn`, `crates/earkeep-framework-tree` and the examples are from [Lucide](https://lucide.dev) or drawn after it. It is under the ISC licence:

> Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2022.
>
> Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.
>
> THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

## Values of design systems

- `earkeep-framework-material` uses colours, sizes, shapes, type and motion that Google publishes as the tokens of Material Design 3 in [material-web](https://github.com/material-components/material-web) and in [Compose Material 3](https://github.com/androidx/androidx/tree/androidx-main/compose/material3) (both Apache-2.0). The `hct` module of `earkeep-framework-style`, which its `scheme` module uses, is an implementation in Rust of the HCT colour space and the tonal palettes of [material-color-utilities](https://github.com/material-foundation/material-color-utilities) (Apache-2.0). The shapes of its loading indicator are the vertices of `MaterialShapes.kt` in Compose Material 3, rounded as `RoundedPolygon.kt` of [androidx graphics-shapes](https://github.com/androidx/androidx/tree/androidx-main/graphics/graphics-shapes) does (both Apache-2.0, Copyright The Android Open Source Project).
- `earkeep-framework-fluent` uses colours and sizes that Microsoft publishes in [WinUI](https://github.com/microsoft/microsoft-ui-xaml) (MIT, Copyright (c) Microsoft Corporation).
- `earkeep-framework-shadcn` uses colours, sizes and shadows of [shadcn/ui](https://github.com/shadcn-ui/ui), whose licence is below, and through it colours of [Tailwind CSS](https://github.com/tailwindlabs/tailwindcss) (MIT, Copyright (c) Tailwind Labs, Inc.).
- `earkeep-framework-apple` uses values chosen to look at home on macOS. It has no code, fonts, icons or images of Apple.

The text of Apache-2.0, for what is from Google and The Android Open Source Project above, is in [`THIRD-PARTY-APACHE-2.0.txt`](THIRD-PARTY-APACHE-2.0.txt). This project itself is under MIT only.

No kit contains a font or an icon of the company whose platform it follows. Apple, macOS, Google, Material Design, Microsoft, Windows, Fluent, shadcn and Tailwind are names of their owners, who have nothing to do with this project and do not endorse it.

## shadcn/ui

shadcn/ui is under the MIT licence:

> Copyright (c) 2023 shadcn
>
> Permission is hereby granted, free of charge, to any person obtaining a copy
> of this software and associated documentation files (the "Software"), to deal
> in the Software without restriction, including without limitation the rights
> to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
> copies of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all
> copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
> IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
> FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
> AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
> LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
> OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
> SOFTWARE.

## Benchmarks

`benchmarks/with-slint` links Slint, which is under the GPL, a royalty-free licence or a commercial one, by choice. The programs in `benchmarks` are for measuring and are not published.
