//! Markdown and CriticMarkup: reading, editing and writing back only what changed.

pub(crate) mod block;
pub mod commit;
pub mod edit;
pub mod endmatter;
pub mod flush;
pub mod format;
pub mod frontmatter;
pub mod history;
pub mod html;
mod inline;
pub mod keys;
mod links;
pub mod node;
pub mod opened;
mod parse;
pub mod print;
pub mod slash;
pub mod source;
pub mod splice;
pub mod yaml;

pub use inline::{normalize_label, unescape};
pub use node::{Doc, Id, Kind, Mark, Node, Span, Tag};
pub use parse::{parse, parse_blocks};
