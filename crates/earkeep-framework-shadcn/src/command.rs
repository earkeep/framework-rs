//! Command: a field that finds what an app can do.

use earkeep_framework::{prelude::*, style::Str};
use earkeep_framework_kit::MenuItem;

use crate::{
    looks::{MUTED_TEXT, TEXT},
    theme::token,
};

/// Commands that belong together, under a heading.
#[derive(Clone, Default, PartialEq)]
pub struct CommandGroup {
    pub title: String,
    pub items: Vec<MenuItem>,
}
impl CommandGroup {
    pub fn new(title: impl Into<String>, items: Vec<MenuItem>) -> Self {
        Self { title: title.into(), items }
    }
}

#[derive(Props)]
pub struct CommandProps {
    pub label: Str,
    pub groups: Vec<CommandGroup>,
    /// What is typed.
    #[prop(default)]
    pub query: Value<String>,
    #[prop(default = "Type a command or search...".into())]
    pub placeholder: Str,
    #[prop(default = "No results found.".into())]
    pub none: Str,
    #[prop(default)]
    pub autofocus: bool,
    /// Told after one has been run.
    #[prop(default)]
    pub on_run: Callback,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

/// The groups with what has every typed word in it, and where in all of them each one is.
fn found(groups: Vec<CommandGroup>, query: &str) -> Vec<(String, Vec<(usize, MenuItem)>)> {
    let query = query.to_lowercase();
    let mut at = 0;
    let mut all = Vec::new();
    for group in groups {
        let fits = |item: &MenuItem| {
            let label = item.label.to_lowercase();
            query.split_whitespace().all(|word| label.contains(word))
        };
        let items: Vec<_> = group.items.into_iter().filter(fits).zip(at..).map(|(item, i)| (i, item)).collect();
        at += items.len();
        if !items.is_empty() {
            all.push((group.title, items));
        }
    }
    all
}

/// Command: type to find, arrows to choose, Enter to run.
#[derive(Default)]
pub struct Command;
#[view]
impl View for Command {
    type Props = CommandProps;
    fn render(&self, props: Props<CommandProps>) -> Template {
        let active = Value::new(0usize);
        let shown = {
            let props = props.clone();
            move || found(props.groups(), &props.query().get())
        };
        let run = {
            let props = props.clone();
            move |item: MenuItem| {
                if !item.is_disabled {
                    item.action.call(());
                    props.on_run().call(());
                }
            }
        };
        let keys = {
            let (shown, active, run) = (shown.clone(), active.clone(), run.clone());
            move |event: &Event| {
                let items: Vec<MenuItem> = shown().into_iter().flat_map(|g| g.1).map(|i| i.1).collect();
                if items.is_empty() {
                    return;
                }
                let now = active.get().min(items.len() - 1);
                // Past what cannot be run.
                let next = |by: usize| {
                    (1..=items.len()).map(|n| (now + n * by) % items.len()).find(|i| !items[*i].is_disabled)
                };
                match &*event.key.key {
                    "ArrowDown" => active.set(next(1).unwrap_or(now)),
                    "ArrowUp" => active.set(next(items.len() - 1).unwrap_or(now)),
                    "Enter" => run(items[now].clone()),
                    _ => return,
                }
                event.prevent_default();
            }
        };
        let is_empty = {
            let shown = shown.clone();
            move || shown().is_empty()
        };
        template! {
            <box style={[COMMAND, props.style()]}>
                <box style={SEARCH}>
                    <icon path="M11 3a8 8 0 1 0 0 16a8 8 0 1 0 0-16M21 21l-4.3-4.3" stroke={2.0} style={GLASS} />
                    <input
                        label={props.label()} placeholder={props.placeholder()} bind={props.query()} inputmode={InputMode::Search} autofocus={props.autofocus()} style={FIELD}
                        on:keydown={|e| keys(e)} on:input={|_| active.set(0)}
                    />
                </box>
                <box role="listbox" label={props.label()} style={LIST}>
                    {is_empty().then(|| template! { <text role="status" style={[MUTED_TEXT, NONE]}>{props.none()}</text> })}
                    {repeat(shown(), |g| (g.0.clone(), g.1.iter().map(|i| (i.0, i.1.label.clone())).collect::<Vec<_>>()), |(title, items)| {
                        let (run, active) = (run.clone(), active.clone());
                        template! {
                            {(!title.is_empty()).then(|| template! { <text style={HEADING}>{title.clone()}</text> })}
                            {repeat(items.clone(), |i| (i.0, i.1.label.clone()), |(i, item)| {
                                let (run, own) = (run.clone(), item.clone());
                                template! {
                                    <button
                                        role="option" focusable={false} label={item.label.clone()} disabled={item.is_disabled}
                                        checked={active.get() == i} style={[LINE, if active.get() == i { ON } else { Style::NONE }]}
                                        on:pointermove={|_| if active.get() != i { active.set(i) }} on:click={|_| run(own.clone())}
                                    >
                                        {item.icon.clone().map(|icon| template! { <icon src={icon.clone()} style={ICON} /> })}
                                        <text style={[TEXT, WORDS]}>{item.label.clone()}</text>
                                        {(!item.keys.is_empty()).then(|| template! { <text style={KEYS}>{item.keys.clone()}</text> })}
                                    </button>
                                }
                            })}
                        }
                    })}
                </box>
            </box>
        }
    }
}
const COMMAND: Style = css! {
    display: flex; flex-direction: column; border: 1px solid $border; border-radius: $radius; background: $popover; overflow: hidden;
};
const SEARCH: Style = css! { display: flex; align-items: center; flex-shrink: 0; gap: 8px; height: 40px; padding: 0 12px; border-bottom: 1px solid $border; };
const GLASS: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; };
const FIELD: Style = css! {
    flex: 1; min-width: 0; height: 38px; padding: 0; border: 0px solid transparent; background: transparent; font-family: $sans;
    font-size: $text-size; color: $ink; &:focus { outline: 0px solid transparent; }
};
const LIST: Style = css! { display: flex; flex-direction: column; max-height: 300px; padding: 4px; overflow-y: auto; };
const NONE: Style = css! { padding: 24px 0; text-align: center; };
const HEADING: Style = css! { flex-shrink: 0; padding: 6px 8px; font-family: $sans; font-size: $text-small; line-height: 16px; font-weight: 500; color: $text-2; };
const LINE: Style = css! {
    flex-shrink: 0; justify-content: flex-start; gap: 8px; height: 32px; padding: 0 8px; border-radius: $radius-small; cursor: default;
    &:disabled { opacity: 0.5; }
};
const ON: Style = css! { background: $hover; };
const ICON: Style = css! { width: 16px; height: 16px; flex-shrink: 0; color: $text-2; };
const WORDS: Style = css! { flex: 1; white-space: nowrap; };
const KEYS: Style = css! { font-family: $sans; font-size: $text-small; letter-spacing: 1.2px; color: $text-2; };

#[derive(Props)]
pub struct CommandDialogProps {
    pub label: Str,
    pub open: Value<bool>,
    pub groups: Vec<CommandGroup>,
}

/// CommandDialog: the same over the page. It closes once something has been run.
#[derive(Default)]
pub struct CommandDialog;
#[view]
impl View for CommandDialog {
    type Props = CommandDialogProps;
    fn render(&self, props: Props<CommandDialogProps>) -> Template {
        template! {
            {props.open().get().then(|| template! {
                <layer modal label={props.label()} style={OVER} on:dismiss={|_| props.open().set(false)}>
                    <Command
                        label={props.label()} groups={props.groups()} autofocus style={RAISED} on:run={|_| props.open().set(false)}
                    />
                </layer>
            })}
        }
    }
}
const OVER: Style = css! {
    display: flex; align-items: flex-start; justify-content: center; padding: 64px 16px 16px; background: $scrim; transition: opacity 200ms ease;
    @starting { opacity: 0; } @leaving { opacity: 0; }
};
const RAISED: Style = css! { width: 512px; max-width: 100%; border-radius: $radius-panel; box-shadow: 0 10px 15px $shadow, 0 4px 6px $shadow; };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_go_on_across_groups_and_empty_groups_go() {
        let item = |label: &str| MenuItem::new(label, || {});
        let groups = || {
            vec![
                CommandGroup::new("Files", vec![item("New file"), item("Open file")]),
                CommandGroup::new("View", vec![item("Zoom in")]),
                CommandGroup::new("Help", vec![item("About this file")]),
            ]
        };
        let labels = |query: &str| -> Vec<(usize, String)> {
            found(groups(), query).into_iter().flat_map(|g| g.1).map(|(i, item)| (i, item.label)).collect()
        };
        assert_eq!(labels("").len(), 4);
        assert_eq!(labels("FILE open"), [(0, "Open file".to_owned())]);
        assert_eq!(labels("file").last().unwrap().0, 2);
        assert_eq!(found(groups(), "file").len(), 2);
        assert!(labels("nothing").is_empty());
    }
}
