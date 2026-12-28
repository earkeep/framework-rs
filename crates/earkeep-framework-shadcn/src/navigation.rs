//! Where one is, and where one can go.

use earkeep_framework::{prelude::*, style::Str};

use crate::{looks::TEXT, theme::token};

#[derive(Props)]
pub struct BreadcrumbProps {
    #[prop(default = "Breadcrumb".into())]
    pub label: Str,
    /// From the top to the page one is on, which is not a link.
    pub places: Vec<String>,
    /// Which one was pressed.
    #[prop(default)]
    pub on_choose: Callback<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// Breadcrumb: the way from the top to this page.
#[derive(Default)]
pub struct Breadcrumb;
#[view]
impl View for Breadcrumb {
    type Props = BreadcrumbProps;
    fn render(&self, props: Props<BreadcrumbProps>) -> Template {
        let places = {
            let props = props.clone();
            move || {
                let last = props.places().len().saturating_sub(1);
                props.places().into_iter().enumerate().map(|(i, p)| (i, p, i == last)).collect::<Vec<_>>()
            }
        };
        template! {
            <box role="navigation" label={props.label()} style={[CRUMBS, props.style()]}>
                {repeat(places(), |p| p.clone(), |(i, place, is_last)| template! {
                    {(i > 0).then(|| template! { <icon path="M9 18l6-6-6-6" stroke={2.0} style={BETWEEN} /> })}
                    {if is_last {
                        template! { <text style={TEXT}>{place.clone()}</text> }
                    } else {
                        template! { <button style={CRUMB} on:click={|_| props.on_choose().call(i)}>{place.clone()}</button> }
                    }}
                })}
            </box>
        }
    }
}
const CRUMBS: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; };
const BETWEEN: Style = css! { width: 14px; height: 14px; flex-shrink: 0; color: $text-2; };
const CRUMB: Style = css! {
    height: 20px; border-radius: 4px; font-family: $sans; font-size: $text-size; font-weight: 400; color: $text-2; cursor: pointer;
    transition: color 150ms ease; &:hover { color: $ink; } &:focus-visible { outline: 3px solid $focus-ring; outline-offset: 0px; }
};

#[derive(Props)]
pub struct PaginationProps {
    #[prop(default = "Pagination".into())]
    pub label: Str,
    pub pages: usize,
    /// From 0.
    pub bind: Value<usize>,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The pages that are shown: the first, the last, and those around this one. `None` is a gap.
fn shown(now: usize, pages: usize) -> Vec<Option<usize>> {
    let mut all = Vec::new();
    for page in 0..pages {
        if page == 0 || page + 1 == pages || page.abs_diff(now) <= 1 {
            all.push(Some(page));
        } else if all.last() != Some(&None) {
            all.push(None);
        }
    }
    all
}

/// Pagination: goes through pages.
#[derive(Default)]
pub struct Pagination;
#[view]
impl View for Pagination {
    type Props = PaginationProps;
    fn render(&self, props: Props<PaginationProps>) -> Template {
        let pages = {
            let props = props.clone();
            move || shown(props.bind().get(), props.pages()).into_iter().enumerate().collect::<Vec<_>>()
        };
        template! {
            <box role="navigation" label={props.label()} style={[PAGES, props.style()]}>
                <button
                    label="Previous page" disabled={props.bind().get() == 0} style={[PAGE, SIDE]}
                    on:click={|_| props.bind().update(|p| *p = p.saturating_sub(1))}
                >
                    <icon path="M15 18l-6-6 6-6" stroke={2.0} style={ICON} />"Previous"
                </button>
                {repeat(pages(), |p| *p, |(_, page)| match page {
                    Some(page) => template! {
                        <button
                            label={format!("Page {}", page + 1)} checked={props.bind().get() == page}
                            style={[PAGE, if props.bind().get() == page { THIS } else { Style::NONE }]} on:click={|_| props.bind().set(page)}
                        >{page + 1}</button>
                    },
                    None => template! { <box style={GAP}><icon path="M5 12h.01M12 12h.01M19 12h.01" stroke={2.5} style={ICON} /></box> },
                })}
                <button
                    label="Next page" disabled={props.bind().get() + 1 >= props.pages()} style={[PAGE, SIDE]}
                    on:click={|_| props.bind().update(|p| *p += 1)}
                >
                    "Next"<icon path="M9 18l6-6-6-6" stroke={2.0} style={ICON} />
                </button>
            </box>
        }
    }
}
const PAGES: Style = css! { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; };
const PAGE: Style = css! {
    min-width: 36px; height: 36px; border: 1px solid transparent; border-radius: $radius; font-family: $sans; font-size: $text-size;
    font-weight: 500; color: $ink; cursor: default; transition: background 150ms ease; &:hover { background: $ghost-hover; }
    &:disabled { opacity: 0.5; } &:focus-visible { border-color: $ring; outline: 3px solid $focus-ring; outline-offset: 0px; }
};
const SIDE: Style = css! { gap: 4px; padding: 0 10px; };
const THIS: Style = css! { border-color: $input; background: $field; box-shadow: 0 1px 2px $shadow-low; };
const GAP: Style = css! { display: flex; align-items: center; justify-content: center; width: 36px; height: 36px; };
const ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $ink; };

#[cfg(test)]
mod tests {
    use super::shown;

    #[test]
    fn far_pages_are_a_gap() {
        assert_eq!(shown(4, 10), [Some(0), None, Some(3), Some(4), Some(5), None, Some(9)]);
        assert_eq!(shown(0, 3), [Some(0), Some(1), Some(2)]);
        assert_eq!(shown(0, 0), []);
    }
}
