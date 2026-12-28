//! Comments beside the words they are about.

use std::cell::{Cell, RefCell};

use earkeep_framework::prelude::*;
use earkeep_framework_native::{Button, Card, Kind, TextField};

use crate::{
    editor::{
        Geometry, Mode, Note, Reply,
        rail::{Card as Slot, arrange, fitted},
    },
    md::{Id, edit::CommentRefusal},
    model::DocModel,
    places::Places,
    theme::token,
};

#[derive(Props)]
pub struct MarginProps {
    pub places: Places,
}

/// A comment being written, and where its words are.
#[derive(Clone, Debug, PartialEq)]
pub struct Writing {
    pub place: Option<(Id, usize)>,
    pub refused: Option<CommentRefusal>,
}

#[view_model]
pub trait MarginViewModel {
    fn notes(&self) -> Vec<Note>;
    fn writing(&self) -> Option<Writing>;
    fn editing(&self) -> Option<usize>;
    fn replying(&self) -> Option<usize>;
    fn can_change(&self) -> bool;
    fn draft(&self) -> &Value<String>;
    fn edit(&self, index: usize);
    fn reply(&self, index: usize);
    fn delete(&self, index: usize);
    /// Saves whichever of the three is being written.
    fn save(&self);
    fn cancel(&self);
}

pub struct MarginVm {
    model: Rc<DocModel>,
    draft: Value<String>,
}
#[service]
impl MarginVm {
    pub fn new(model: Rc<DocModel>) -> Self {
        Self { model, draft: Value::default() }
    }
}
impl MarginViewModel for MarginVm {
    #[computed]
    fn notes(&self) -> Vec<Note> {
        self.model.read(|e| e.notes()).unwrap_or_default()
    }
    #[computed]
    fn writing(&self) -> Option<Writing> {
        self.model.read(|e| Some(Writing { place: e.composer_place(), refused: e.composer()?.refused })).flatten()
    }
    #[computed]
    fn editing(&self) -> Option<usize> {
        self.model.read(|e| e.editing_note()).flatten()
    }
    #[computed]
    fn replying(&self) -> Option<usize> {
        self.model.read(|e| e.replying_to()).flatten()
    }
    #[computed]
    fn can_change(&self) -> bool {
        self.model.read(|e| e.mode() != Mode::View && e.can_change()).unwrap_or(false)
    }
    fn draft(&self) -> &Value<String> {
        &self.draft
    }
    fn edit(&self, index: usize) {
        let text = self.notes().get(index).map(|n| n.text.clone()).unwrap_or_default();
        self.draft.set(text);
        self.model.change(|e| e.edit_note(index));
    }
    fn reply(&self, index: usize) {
        self.draft.set(String::new());
        self.model.change(|e| e.reply_to(index));
    }
    fn delete(&self, index: usize) {
        self.model.change(|e| e.delete_note(index));
    }
    fn save(&self) {
        let text = self.draft.get();
        self.model.change(|e| {
            if let Some(index) = e.editing_note() {
                e.save_note(index, &text);
            } else if let Some(index) = e.replying_to() {
                e.save_reply(index, &text);
            } else {
                e.submit_comment(&text);
            }
        });
        let open =
            self.model.read(|e| e.composer().is_some() || e.editing_note().is_some() || e.replying_to().is_some());
        if open != Some(true) {
            self.draft.set(String::new());
            self.model.focus_page();
        }
    }
    fn cancel(&self) {
        self.draft.set(String::new());
        self.model.change(|e| e.close_notes());
        self.model.focus_page();
    }
}

#[derive(Default)]
pub struct Margin {
    rail: ElementRef,
    /// The cards, with the one being written last.
    cards: RefCell<Vec<ElementRef>>,
    tops: Value<Vec<f32>>,
    reading: Value<Option<String>>,
    /// Where the comment being written wants to be. Once saved, its card stays there.
    written: Cell<Option<f32>>,
    places: RefCell<Places>,
}

impl Margin {
    fn card(&self, index: usize) -> ElementRef {
        let mut cards = self.cards.borrow_mut();
        while cards.len() <= index {
            cards.push(ElementRef::default());
        }
        cards[index].clone()
    }
    fn arrange(&self, notes: &[Note], writing: Option<&Writing>, busy: Option<usize>) {
        let Some(rail) = self.rail.bounds() else { return };
        let places = self.places.borrow();
        let wanted = |place: Option<(Id, usize)>| {
            let caret = place.and_then(|(line, at)| places.caret(line, at));
            caret.map_or(0.0, |r| r.y - rail.y)
        };
        let height = |i: usize| self.card(i).bounds().map_or(0.0, |r| r.h);
        let name = |i: usize| notes[i].id.clone().unwrap_or_else(|| format!("new {i}"));
        let mut cards: Vec<Slot> = notes
            .iter()
            .enumerate()
            .map(|(i, note)| Slot {
                wanted: wanted(note.place),
                height: height(i),
                name: name(i),
                focused: busy == Some(i),
                lit: note.active,
                is_new: false,
            })
            .collect();
        // One that was new when it was read has its id now.
        let reading = self.reading.get();
        let was_new = reading.as_ref().and_then(|r| r.strip_prefix("new ")?.parse::<usize>().ok());
        let mut reading = was_new.filter(|i| *i < notes.len()).map(name).or(reading);
        let written = self.written.take();
        if let Some(writing) = writing {
            let i = cards.len();
            let wanted = wanted(writing.place);
            self.written.set(Some(wanted));
            cards.push(Slot { wanted, height: height(i), is_new: true, ..Slot::default() });
        }
        if let Some(at) = written.filter(|_| writing.is_none()) {
            let mut saved = (0..notes.len()).filter(|i| notes[*i].id.is_none() && (cards[*i].wanted - at).abs() < 1.0);
            reading = saved.next_back().map(name).or(reading);
        }
        // The one that is read is moved into the window, if its words are at the very bottom.
        let view = places.desk().bounds().map(|r| (r.y, r.bottom()));
        let arranged = arrange(&cards, reading, |card| fitted(card.wanted, card.height, view, rail.y));
        self.reading.set(arranged.reading);
        self.tops.set(arranged.tops);
    }
}

#[view]
impl View for Margin {
    type Vm = dyn MarginViewModel;
    type Props = MarginProps;

    fn connected(self: Rc<Self>, vm: Rc<Self::Vm>, life: Life) {
        let all = life.clone();
        life.effect(move || {
            self.places.borrow().laid_out();
            let (notes, writing, busy) = (vm.notes(), vm.writing(), vm.editing().or(vm.replying()));
            let this = self.clone();
            // After the next frame, when everything has its size.
            all.after(Duration::ZERO, move || this.arrange(&notes, writing.as_ref(), busy));
        });
    }

    fn render(self: Rc<Self>, vm: Rc<Self::Vm>, props: Props<MarginProps>) -> Template {
        self.places.replace(props.places());
        template! {
            {(!vm.notes().is_empty() || vm.writing().is_some()).then(|| template! {
                <box style={RAIL} ref={self.rail} role="list" label="Comments">
                    {repeat(0..vm.notes().len(), |i| *i, |i| template! { {self.note(i, &vm)} })}
                    {vm.writing().map(|w| self.composer(vm.notes().len(), &w, &vm))}
                </box>
            })}
        }
    }
}

impl Margin {
    fn place(&self, index: usize) -> Style {
        match self.tops.with(|t| t.get(index).copied()) {
            Some(top) => css! { top: {top}px; },
            None => css! { opacity: 0; },
        }
    }
    fn note(self: &Rc<Self>, index: usize, vm: &Rc<dyn MarginViewModel>) -> Template {
        let (this, vm) = (self.clone(), vm.clone());
        let Some(note) = vm.notes().get(index).cloned() else { return Template::Empty };
        let (editing, replying) = (vm.editing() == Some(index), vm.replying() == Some(index));
        let places = self.places.borrow().clone();
        let answers = note.replies.len();
        template! {
            <box
                role="listitem" label={format!("Comment: {}", note.text)} ref={this.card(index)}
                style={[PLACE, this.place(index)]} on:resize={|_| places.moved()}
            >
                <Card style={if note.active { CARD.then(&ACTIVE) } else { CARD }}>
                    <text style={BY}>{if note.by.is_empty() { "Someone".to_owned() } else { note.by.clone() }}<span style={AT}>{day(&note.at)}</span></text>
                    {if editing {
                        form(&vm, "Edit comment", "Save")
                    } else {
                        template! { <text style={BODY}>{note.text.clone()}</text> }
                    }}
                    {note.replies.iter().map(answer).collect::<Vec<_>>()}
                    {replying.then(|| form(&vm, "Reply", "Reply"))}
                    {(vm.can_change() && !editing && !replying).then(|| template! {
                        <box style={ACTIONS}>
                            {note.id.is_some().then(|| template! {
                                <Button kind={Kind::Plain} style={QUIET} on:click={|_| vm.reply(index)}>"Reply"</Button>
                            })}
                            <Button kind={Kind::Plain} style={QUIET} on:click={|_| vm.edit(index)}>"Edit"</Button>
                            <Button
                                kind={Kind::Plain} style={QUIET} on:click={|_| vm.delete(index)}
                                label={if answers > 0 { "Delete with its replies" } else { "Delete" }}
                            >"Delete"</Button>
                        </box>
                    })}
                </Card>
            </box>
        }
    }
    fn composer(self: &Rc<Self>, index: usize, writing: &Writing, vm: &Rc<dyn MarginViewModel>) -> Template {
        let (this, vm, places) = (self.clone(), vm.clone(), self.places.borrow().clone());
        let refused = writing.refused.map(|refusal| match refusal {
            CommentRefusal::EmptyRange => "The words are gone.",
            CommentRefusal::EmptyBody => "Write something first.",
            CommentRefusal::RangeUnwrappable => "These words can't have a comment.",
            CommentRefusal::BodyUnwrappable => "A comment can't have these signs in it: <<}",
        });
        template! {
            <box
                role="listitem" label="New comment" ref={this.card(index)} style={[PLACE, this.place(index)]}
                on:resize={|_| places.moved()}
            >
                <Card style={CARD.then(&ACTIVE)}>
                    {form(&vm, "Comment", "Comment")}
                    {refused.map(|r| template! { <text style={REFUSED} role="alert">{r}</text> })}
                </Card>
            </box>
        }
    }
}

fn answer(reply: &Reply) -> Template {
    let reply = reply.clone();
    template! {
        <box style={REPLY}>
            <text style={BY}>{reply.by.clone()}<span style={AT}>{day(&reply.at)}</span></text>
            <text style={BODY}>{reply.text.clone()}</text>
        </box>
    }
}

fn form(vm: &Rc<dyn MarginViewModel>, label: &'static str, save: &'static str) -> Template {
    let vm = vm.clone();
    template! {
        <box
            style={FORM}
            on:keydown={|e| match (&*e.key.key, e.modifiers.cmd()) {
                ("Escape", _) => { e.prevent_default(); vm.cancel() }
                ("Enter", true) => { e.prevent_default(); vm.save() }
                _ => {}
            }}
        >
            <TextField label={label} bare multiline bind={vm.draft().clone()} autofocus />
            <box style={ACTIONS}>
                <Button
                    kind={Kind::Primary} style={SAVE} disabled={vm.draft().get().trim().is_empty()} on:click={vm.save}
                >{save}</Button>
                <Button kind={Kind::Plain} style={QUIET} on:click={vm.cancel}>"Cancel"</Button>
            </box>
        </box>
    }
}

/// The date of an ISO time.
fn day(at: &str) -> String {
    at.get(..10).map(|d| format!("  {d}")).unwrap_or_default()
}

const RAIL: Style = css! {
    position: relative; width: 268px; flex-shrink: 0; align-self: stretch;
    @media (max-width: 860px) { width: auto; display: flex; flex-direction: column; gap: 8px; padding-bottom: 28px; }
};
const PLACE: Style = css! {
    position: absolute; left: 0; right: 0; display: flex; flex-direction: column; transition: opacity 120ms;
    @media (max-width: 860px) { position: static; }
};
/// The border is as wide in every kit and when active, so no card changes its height.
const CARD: Style = css! { gap: 4px; padding: 10px 12px; border: 1px solid $border; };
const ACTIVE: Style = css! { border: 1px solid $noted-strong; box-shadow: 0 6px 20px $shadow; };
const BY: Style = css! { font-family: $sans; font-weight: 600; font-size: $text-small; white-space: pre-wrap; };
const AT: Style = css! { font-weight: 400; color: $text-3; };
const BODY: Style = css! { font-family: $sans; font-size: $text-size; white-space: pre-wrap; };
const REPLY: Style = css! {
    display: flex; flex-direction: column; gap: 2px; margin-top: 4px; padding-top: 6px; border-top: 1px solid $border;
};
const ACTIONS: Style = css! { display: flex; gap: 4px; margin-top: 4px; };
const QUIET: Style = css! { height: 28px; padding: 0 8px; };
const FORM: Style = css! { display: flex; flex-direction: column; gap: 4px; };
const SAVE: Style = css! { height: 28px; padding: 0 12px; };
const REFUSED: Style = css! { font-family: $sans; color: $danger; font-size: $text-small; };

stories! { title: "Components/All", rows: { "Comments": [a_thread, only_reading, writing_one] } }

fn said(text: &str, active: bool) -> Note {
    Note {
        id: Some("c1".into()),
        text: text.into(),
        by: "Sam".into(),
        at: "2026-12-01T09:30:00Z".into(),
        replies: vec![],
        place: None,
        active,
    }
}
fn story(stub: MarginStub) -> Story<Margin> {
    Story::of(stub).props(MarginProps { places: Places::default() }).size(300.0, 320.0)
}
#[story]
fn a_thread() -> Story<Margin> {
    let reply = Reply { by: "Alex".into(), at: "2026-12-01T10:05:00Z".into(), text: "By mail.".into() };
    let note = Note { replies: vec![reply], ..said("By mail, or in the app?", true) };
    story(MarginStub { notes: vec![note].into(), can_change: true.into(), ..Default::default() })
}
#[story]
fn only_reading() -> Story<Margin> {
    story(MarginStub { notes: vec![said("Is that right?", false)].into(), ..Default::default() })
}
#[story]
fn writing_one() -> Story<Margin> {
    let writing = Writing { place: None, refused: Some(CommentRefusal::BodyUnwrappable) };
    story(MarginStub {
        writing: Some(writing).into(),
        draft: Value::new("See <<} here".to_owned()),
        ..Default::default()
    })
}
