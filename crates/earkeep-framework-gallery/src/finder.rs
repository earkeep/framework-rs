//! A field over a list that it narrows, for the pickers and for the search.
use earkeep_framework::prelude::*;

use crate::{icons, stage::Choice, theme::token};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub value: String,
    pub name: String,
    /// Where it is, beside its name.
    pub place: String,
    pub chosen: bool,
}

/// What there is for what is typed.
#[derive(Clone)]
pub struct Finds(Rc<dyn Fn(&str) -> Vec<Found>>);
impl Finds {
    pub fn new(f: impl Fn(&str) -> Vec<Found> + 'static) -> Self {
        Self(Rc::new(f))
    }
}
impl PartialEq for Finds {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Props)]
pub struct FinderProps {
    pub label: String,
    pub placeholder: String,
    pub nothing: String,
    pub finds: Finds,
    pub on_pick: Callback<String>,
    pub on_close: Callback,
}

#[derive(Default)]
pub struct Finder {
    query: Value<String>,
    active: Value<usize>,
    row: ElementRef,
}

#[view]
impl View for Finder {
    fn connected(self: Rc<Self>, life: Life) {
        let all = life.clone();
        life.effect(move || {
            self.active.get();
            let row = self.row.clone();
            all.after(Duration::ZERO, move || row.scroll_into_view());
        });
    }

    fn render(self: Rc<Self>, props: Props<FinderProps>) -> Template {
        let query = self.query.clone();
        let of = props.clone();
        let found = move || (of.finds().0)(&query.get());
        let count = found.clone();
        let (keys, moves) = (props.clone(), self.clone());
        let press = move |e: &Event| {
            let (all, at) = (count(), moves.active.get());
            let go = |to: usize| moves.active.set(to.min(all.len().saturating_sub(1)));
            match &*e.key.key {
                "ArrowDown" => go(at + 1),
                "ArrowUp" => go(at.saturating_sub(1)),
                "PageDown" => go(at + 8),
                "PageUp" => go(at.saturating_sub(8)),
                "Enter" => {
                    if let Some(row) = all.get(at) {
                        keys.on_pick().call(row.value.clone());
                    }
                }
                "Escape" | "Tab" => keys.on_close().call(()),
                _ => return,
            }
            // These are the list's, and nobody else's.
            e.prevent_default();
            e.stop();
        };
        let none = found.clone();
        let rows = move || found().into_iter().enumerate().collect::<Vec<_>>();
        template! {
            <box style={FINDER} on:keydown$capture={|e| press(e)}>
                <input
                    style={FIELD} label={props.label()} placeholder={props.placeholder()} bind={self.query} inputmode={InputMode::Search} autofocus
                    on:input={|_| self.active.set(0)}
                />
                <box style={LIST} role="list" label={props.label()} on:pointerdown={|e| e.prevent_default()}>
                    {repeat(rows(), |(_, f)| f.value.clone(), |(i, f)| {
                        let (at, value) = (i, f.value.clone());
                        template! {
                            <box style={LINE}>
                                <button
                                    style={[ROW, if self.active.get() == at { ACTIVE } else { Style::NONE }]}
                                    label={f.name.clone()} checked={f.chosen}
                                    on:pointermove={|_| self.active.set(at)}
                                    on:click={|_| props.on_pick().call(value.clone())}
                                >
                                    <text style={[NAME, if f.chosen || !f.place.is_empty() { STRONG } else { Style::NONE }]}>{f.name.clone()}</text>
                                    <text style={PLACE}>{f.place.clone()}</text>
                                </button>
                                // Only the one that the keys are on has to be in view.
                                {(self.active.get() == at).then(|| template! { <box ref={self.row} style={HERE} /> })}
                            </box>
                        }
                    })}
                </box>
                {none().is_empty().then(|| template! { <text style={NOTHING}>{props.nothing()}</text> })}
            </box>
        }
    }
}

#[derive(Props)]
pub struct SelectProps {
    pub label: String,
    pub choices: Vec<Choice>,
    pub value: String,
    pub width: f32,
    pub on_pick: Callback<String>,
}

/// A button with what is picked, which opens a [`Finder`] over everything there is.
#[derive(Default)]
pub struct Select {
    open: Value<bool>,
    around: ElementRef,
}

#[view]
impl View for Select {
    fn render(self: Rc<Self>, props: Props<SelectProps>) -> Template {
        let shown = props.clone();
        let picked = move || {
            let value = shown.value();
            shown.choices().into_iter().find(|c| c.value == value).map(|c| c.label).unwrap_or_default()
        };
        let of = props.clone();
        let finds = Finds::new(move |query| {
            let (query, value) = (query.to_lowercase(), of.value());
            let fits = |c: &Choice| c.label.to_lowercase().contains(query.trim());
            let row =
                |c: Choice| Found { chosen: c.value == value, value: c.value, name: c.label, place: String::new() };
            of.choices().into_iter().filter(fits).map(row).collect()
        });
        let name = picked.clone();
        template! {
            <box
                style={[SELECT, css! { width: {props.width()}px; }]} ref={self.around}
                on:pointerdown$window={|e| {
                    if self.open.get() && !e.bounds().contains(e.position) && !self.menu_has(e) {
                        self.open.set(false);
                    }
                }}
            >
                <button
                    style={[TRIGGER, if self.open.get() { OPEN } else { Style::NONE }]}
                    label={format!("{}: {}", props.label(), name())} on:click={|_| self.open.toggle()}
                >
                    <text style={PICKED}>{picked()}</text>
                    <icon src={icons::chevron()} style={[CHEVRON, if self.open.get() { TURNED } else { Style::NONE }]} />
                </button>
                {self.open.get().then(|| template! {
                    <box style={MENU}>
                        <Finder
                            label={format!("Search: {}", props.label())} placeholder="Search" nothing="No matches"
                            finds={finds.clone()}
                            on:pick={|value: String| { self.open.set(false); props.on_pick().call(value.clone()) }}
                            on:close={|_| self.open.set(false)}
                        />
                    </box>
                })}
            </box>
        }
    }
}

impl Select {
    /// The menu hangs out of the select.
    fn menu_has(&self, e: &Event) -> bool {
        self.around.bounds().is_some_and(|r| {
            let p = e.position;
            p.y >= r.y && p.y <= r.bottom() + 8.0 + MENU_HEIGHT && p.x >= r.x && p.x <= r.x + r.w.max(MENU_WIDTH)
        })
    }
}
const MENU_HEIGHT: f32 = 400.0;
const MENU_WIDTH: f32 = 280.0;

const FINDER: Style = css! { display: flex; flex-direction: column; min-height: 0; };
const FIELD: Style = css! {
    flex-shrink: 0; height: 32px; margin-bottom: 4px; padding: 0 8px; font-size: 13px; background: $bg;
    border: 1px solid $border-input; border-radius: 8px;
};
const LIST: Style = css! { display: flex; flex-direction: column; min-height: 0; overflow-y: auto; };
const LINE: Style = css! { position: relative; flex-shrink: 0; };
const HERE: Style = css! { position: absolute; inset: 0; pointer-events: none; };
const ROW: Style = css! {
    width: 100%; justify-content: flex-start; align-items: baseline; gap: 8px; padding: 4px 8px; border-radius: 8px;
    font-size: 13px; font-weight: 400; color: $text-2;
};
const ACTIVE: Style = css! { background: $soft; color: $ink; };
const NAME: Style = css! { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; };
const STRONG: Style = css! { font-weight: 600; color: $ink; };
const PLACE: Style = css! {
    flex: 1; min-width: 0; font-size: 12px; color: $text-3; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
};
const NOTHING: Style = css! { padding: 4px 8px; font-size: 12px; color: $text-3; };
const SELECT: Style = css! { position: relative; min-width: 0; };
const TRIGGER: Style = css! {
    width: 100%; height: 32px; gap: 8px; padding: 0 8px; font-size: 13px; font-weight: 400; color: $ink; background: $bg;
    border: 1px solid $border-input; border-radius: 8px;
};
const OPEN: Style = css! { border-color: $accent; box-shadow: 0 0 0 3px $soft; };
const PICKED: Style = css! { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; };
const CHEVRON: Style = css! { color: $text-3; transition: transform 0.15s ease; };
const TURNED: Style = css! { transform: rotate(180deg); };
const MENU: Style = css! {
    position: absolute; top: 40px; left: 0; z-index: 20; display: flex; flex-direction: column; min-width: 100%;
    width: 280px; max-height: 400px; padding: 4px; background: $paper; border: 1px solid $border; border-radius: 12px;
    box-shadow: 0 8px 28px $shadow; overflow: clip;
};
