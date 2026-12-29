//! Taffy on this tree.

use earkeep_framework_scene::Rect;
use earkeep_framework_style::{OverflowWrap, TextOverflow, WhiteSpace};
use earkeep_framework_text::{Paragraph, Span};
use slotmap::{Key, KeyData};
use taffy::{
    AvailableSpace, Baselines, CacheTree, LayoutInput, LayoutOutput, LayoutPartialTree, ResolveOrZero, RunMode, Size,
    TraversePartialTree, compute_block_layout, compute_cached_layout, compute_flexbox_layout, compute_grid_layout,
    compute_hidden_layout, compute_leaf_layout, compute_oof_layout, compute_root_layout,
};

use crate::{NodeId, Tag, tree::Inner};

fn id(of: taffy::NodeId) -> NodeId {
    KeyData::from_ffi(of.into()).into()
}
fn taffy_id(of: &NodeId) -> taffy::NodeId {
    of.data().as_ffi().into()
}

impl TraversePartialTree for Inner {
    type ChildIter<'a> = std::iter::Map<std::slice::Iter<'a, NodeId>, fn(&NodeId) -> taffy::NodeId>;

    fn child_ids(&self, parent: taffy::NodeId) -> Self::ChildIter<'_> {
        self.nodes[id(parent)].boxes.iter().map(taffy_id)
    }
    fn child_count(&self, parent: taffy::NodeId) -> usize {
        self.nodes[id(parent)].boxes.len()
    }
    fn get_child_id(&self, parent: taffy::NodeId, index: usize) -> taffy::NodeId {
        taffy_id(&self.nodes[id(parent)].boxes[index])
    }
}
impl taffy::TraverseTree for Inner {}

impl CacheTree for Inner {
    fn cache_get(&self, node: taffy::NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.nodes[id(node)].cache.get(input)
    }
    fn cache_store(&mut self, node: taffy::NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.nodes[id(node)].cache.store(input, output);
    }
    fn cache_clear(&mut self, node: taffy::NodeId) {
        self.nodes[id(node)].cache.clear();
    }
}

impl LayoutPartialTree for Inner {
    type CoreContainerStyle<'a> = &'a taffy::Style;
    type CustomIdent = String;

    fn get_core_container_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
    fn set_unrounded_layout(&mut self, node: taffy::NodeId, layout: &taffy::Layout) {
        self.nodes[id(node)].layout = *layout;
    }
    fn compute_child_layout(&mut self, node: taffy::NodeId, inputs: LayoutInput) -> LayoutOutput {
        if inputs.run_mode == RunMode::PerformHiddenLayout || self.nodes[id(node)].taffy.display == taffy::Display::None
        {
            return compute_hidden_layout(self, node);
        }
        compute_cached_layout(self, node, inputs, |tree, node, inputs| {
            let key = id(node);
            let of = &tree.nodes[key];
            let mut output = match of.tag {
                Tag::Text
                | Tag::Span
                | Tag::Chars
                | Tag::Input
                | Tag::TextArea
                | Tag::Checkbox
                | Tag::Icon
                | Tag::Canvas
                | Tag::WebView
                | Tag::Image => tree.leaf(key, inputs),
                _ => match of.taffy.display {
                    taffy::Display::Flex => compute_flexbox_layout(tree, node, inputs),
                    taffy::Display::Grid => compute_grid_layout(tree, node, inputs),
                    _ => compute_block_layout(tree, node, inputs, None),
                },
            };
            if inputs.run_mode == RunMode::PerformLayout {
                compute_oof_layout(tree, node, &mut output);
            }
            output
        })
    }
}

impl taffy::LayoutContainingBlock for Inner {
    type OofItemStyle<'a> = &'a taffy::Style;

    fn get_oof_item_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
    fn clear_hoisted_children(&mut self, node: taffy::NodeId) {
        self.nodes[id(node)].hoisted.clear();
    }
    fn add_hoisted_children(&mut self, node: taffy::NodeId, hoisted: &[taffy::NodeId]) {
        self.nodes[id(node)].hoisted.extend(hoisted.iter().map(|h| id(*h)));
    }
}
impl taffy::LayoutBlockContainer for Inner {
    type BlockContainerStyle<'a> = &'a taffy::Style;
    type BlockItemStyle<'a> = &'a taffy::Style;

    fn get_block_container_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
    fn get_block_child_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
}
impl taffy::LayoutFlexboxContainer for Inner {
    type FlexboxContainerStyle<'a> = &'a taffy::Style;
    type FlexboxItemStyle<'a> = &'a taffy::Style;

    fn get_flexbox_container_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
    fn get_flexbox_child_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
}
impl taffy::LayoutGridContainer for Inner {
    type GridContainerStyle<'a> = &'a taffy::Style;
    type GridItemStyle<'a> = &'a taffy::Style;

    fn get_grid_container_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
    fn get_grid_child_style(&self, node: taffy::NodeId) -> &taffy::Style {
        &self.nodes[id(node)].taffy
    }
}

const INPUT_WIDTH: f32 = 180.0;
const TEXTAREA_LINES: f32 = 3.0;

impl Inner {
    pub fn run_layout(&mut self) {
        let window =
            Size { width: AvailableSpace::Definite(self.size.0), height: AvailableSpace::Definite(self.size.1) };
        for root in std::iter::once(self.root).chain(self.layers.clone()) {
            compute_root_layout(self, taffy_id(&root), window);
        }
        self.reflow = false;
    }

    /// The size of an element that has no boxes inside.
    fn leaf(&mut self, node: NodeId, inputs: LayoutInput) -> LayoutOutput {
        let style = self.nodes[node].taffy.clone();
        let mut baseline = None;
        // What is known is the size of the whole box, and what is measured goes inside of its insets.
        let around = |sides: taffy::Rect<taffy::LengthPercentage>| {
            sides.resolve_or_zero(inputs.parent_size.width, |_, _| 0.0).sum_axes()
        };
        let insets = around(style.padding) + around(style.border);
        let inside = |size: Option<f32>, inset: f32| size.map(|size| (size - inset).max(0.0));
        let mut output = compute_leaf_layout(
            inputs,
            &style,
            |_, _| 0.0,
            |known, space| {
                let known =
                    Size { width: inside(known.width, insets.width), height: inside(known.height, insets.height) };
                let (size, line) = self.measure(node, known, space);
                baseline = line;
                size
            },
        );
        if let Some(line) = baseline {
            let of = &self.nodes[node];
            let units = self.units(of.font.size);
            let above = units.px_or_zero(&of.sheet.padding_top) + units.px_or_zero(&of.sheet.border_top_width);
            output.baselines = Baselines::from_first(Some(above + line));
        }
        output
    }

    fn measure(
        &mut self,
        node: NodeId,
        known: Size<Option<f32>>,
        space: Size<AvailableSpace>,
    ) -> (Size<f32>, Option<f32>) {
        let sized = |w: f32, h: f32| Size { width: known.width.unwrap_or(w), height: known.height.unwrap_or(h) };
        match self.nodes[node].tag {
            Tag::Text | Tag::Chars | Tag::Span => {
                let mut paragraph = self.take_paragraph(node);
                let (min, max) = paragraph.content_widths();
                let breaks = self.nodes[self.paragraph_owner(node)].sheet.overflow_wrap != OverflowWrap::Normal;
                let width = known.width.unwrap_or(match space.width {
                    AvailableSpace::Definite(w) if breaks => max.min(w),
                    AvailableSpace::MinContent => min,
                    AvailableSpace::MaxContent => max,
                    AvailableSpace::Definite(w) => max.min(w.max(min)),
                });
                let empty = paragraph.text().is_empty();
                let (_, height) = paragraph.fit(Some(width));
                let line = paragraph.first_baseline();
                self.nodes[node].paragraph = Some(paragraph);
                if empty { (sized(0.0, 0.0), None) } else { (sized(width, height), Some(line)) }
            }
            tag @ (Tag::Input | Tag::TextArea) => {
                let width = known.width.unwrap_or(INPUT_WIDTH);
                let style = self.text_style(node);
                let editor = self.nodes[node].editor.as_mut().expect("inputs have an editor");
                editor.set_style(&style);
                let height = editor.height_in(width);
                let line = editor.first_baseline();
                let lines = if tag == Tag::TextArea { TEXTAREA_LINES } else { 1.0 };
                let one = height / editor.line_count() as f32;
                (sized(INPUT_WIDTH, height.max(one * lines)), Some(line))
            }
            Tag::Image => {
                let Some(image) = &self.nodes[node].attrs.image else { return (sized(0.0, 0.0), None) };
                let (w, h) = image.size();
                let size = match (known.width, known.height) {
                    (Some(width), None) => Size { width, height: width * h / w.max(0.01) },
                    (None, Some(height)) => Size { width: height * w / h.max(0.01), height },
                    _ => sized(w, h),
                };
                (size, None)
            }
            _ => (sized(0.0, 0.0), None),
        }
    }

    /// Prepares an input's text for a width, and returns its size.
    pub fn fit_editor(&mut self, node: NodeId, width: f32) -> (f32, f32) {
        let style = self.text_style(node);
        let editor = self.nodes[node].editor.as_mut().expect("inputs have an editor");
        editor.set_style(&style);
        editor.set_width(width);
        editor.size()
    }

    /// The element that styles a paragraph: strings in a box look as the box says.
    pub fn paragraph_owner(&self, node: NodeId) -> NodeId {
        let of = &self.nodes[node];
        if of.tag == Tag::Chars { of.parent.unwrap_or(node) } else { node }
    }

    /// The paragraph of a `text`, or of a row of strings, which belongs to the first of them.
    /// Taken out so that it can be worked on; put it back.
    pub fn take_paragraph(&mut self, node: NodeId) -> Paragraph {
        if let Some(paragraph) = self.nodes[node].paragraph.take() {
            return paragraph;
        }
        let owner = self.paragraph_owner(node);
        let mut parts = Vec::new();
        if owner == node {
            self.collect_spans(node, &mut parts);
        } else {
            let siblings = &self.nodes[owner].children;
            let from = siblings.iter().position(|c| *c == node).unwrap_or(0);
            for &child in siblings[from..].iter().take_while(|c| self.nodes[**c].is_inline()) {
                self.collect_spans(child, &mut parts);
            }
        }
        let sheet = &self.nodes[owner].sheet;
        let (align, space) = (sheet.text_align, sheet.white_space);
        let wrap = (space != WhiteSpace::NoWrap).then_some(sheet.overflow_wrap);
        if !matches!(space, WhiteSpace::PreWrap) {
            collapse(&mut parts);
        }
        let mut owners = Vec::new();
        let mut spans = Vec::new();
        for (owner, text) in parts {
            spans.push(Span { text, style: self.text_style(owner) });
            owners.push(owner);
        }
        if spans.is_empty() {
            // The caret of an empty text is as high as that of a full one.
            spans.push(Span { text: String::new(), style: self.text_style(owner) });
            owners.push(owner);
        }
        self.nodes[node].span_owners = owners;
        Paragraph::new(spans, wrap, align)
    }

    fn collect_spans(&self, node: NodeId, out: &mut Vec<(NodeId, String)>) {
        let of = &self.nodes[node];
        if of.tag == Tag::Chars {
            out.push((of.parent.unwrap_or(node), of.chars.clone()));
        }
        of.children.iter().for_each(|c| self.collect_spans(*c, out));
    }

    pub fn has_ellipsis(&self, owner: NodeId) -> bool {
        self.nodes[owner].sheet.text_overflow == TextOverflow::Ellipsis && !self.wraps(owner)
    }

    /// Where the inside of an element's border is, for its own children to scroll in.
    pub fn inner_rect(&self, node: NodeId) -> Rect {
        let of = &self.nodes[node];
        of.placed.rect.inset(of.borders())
    }
}

/// White space as CSS treats it: any run of it is one space, and there is none at the ends.
fn collapse(parts: &mut [(NodeId, String)]) {
    let mut after_space = true;
    for (_, text) in parts.iter_mut() {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            let space = matches!(c, ' ' | '\n' | '\t' | '\r');
            if !space {
                out.push(c);
            } else if !after_space {
                out.push(' ');
            }
            after_space = space;
        }
        *text = out;
    }
    for (_, text) in parts.iter_mut().rev() {
        text.truncate(text.trim_end_matches(' ').len());
        if !text.is_empty() {
            break;
        }
    }
}
