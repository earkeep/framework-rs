//! Messages that come for a while and go: snackbars and toasts.
//!
//! An app keeps one [`Toasts`], puts a [`toaster`] on its page and calls [`Toasts::show`] from
//! anywhere. No more than a few are on show at once; the rest wait their turn. The time of one
//! stands still while the pointer or the focus is on it.

use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use earkeep_framework::{
    lifecycle::clock::{self, TimerId},
    prelude::*,
    style::Str,
};

use crate::Tone;

/// One message.
#[derive(Clone, Default, PartialEq)]
pub struct Toast {
    pub text: String,
    /// A second line, where the kit has room for one.
    pub detail: String,
    /// The name of a button, and what it does. The toast goes when it is pressed.
    pub action: Option<(String, Callback)>,
    /// Shows a button that dismisses it.
    pub is_closable: bool,
    pub icon: Option<Picture>,
    pub tone: Tone,
    lasts: Option<Option<Duration>>,
}

/// How long one without an action stays.
const SHORT: Duration = Duration::from_secs(4);

impl Toast {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
    pub fn action<R>(mut self, name: impl Into<String>, action: impl Fn() -> R + 'static) -> Self {
        self.action = Some((name.into(), Callback::new(move |()| action())));
        self
    }
    pub fn closable(mut self) -> Self {
        self.is_closable = true;
        self
    }
    pub fn icon(mut self, icon: impl Into<Picture>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Left out, one with an action stays until it is dismissed, and others a few seconds.
    pub fn lasts(mut self, time: Duration) -> Self {
        self.lasts = Some(Some(time));
        self
    }
    /// It stays until it is dismissed.
    pub fn stays(mut self) -> Self {
        self.lasts = Some(None);
        self
    }
    fn time(&self) -> Option<Duration> {
        self.lasts.unwrap_or_else(|| self.action.is_none().then_some(SHORT))
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Time {
    /// Not on show yet, or there is no end.
    Still(Option<Duration>),
    Running(TimerId, Duration),
}

struct State {
    limit: usize,
    next: Cell<u64>,
    shown: List<(u64, Toast)>,
    times: RefCell<Vec<(u64, Time)>>,
    held: RefCell<Vec<u64>>,
}

/// The messages of an app, and those that wait.
#[derive(Clone)]
pub struct Toasts(Rc<State>);

impl Default for Toasts {
    /// One at a time, as a snackbar.
    fn default() -> Self {
        Self::new(1)
    }
}

impl PartialEq for Toasts {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Toasts {
    /// With no more than `limit` on show at once.
    pub fn new(limit: usize) -> Self {
        Self(Rc::new(State {
            limit: limit.max(1),
            next: Cell::new(0),
            shown: List::default(),
            times: RefCell::default(),
            held: RefCell::default(),
        }))
    }

    /// Returns what [`Toasts::dismiss`] takes.
    pub fn show(&self, toast: Toast) -> u64 {
        let id = self.0.next.get() + 1;
        self.0.next.set(id);
        self.0.times.borrow_mut().push((id, Time::Still(toast.time())));
        self.0.shown.push((id, toast));
        self.schedule();
        id
    }

    pub fn dismiss(&self, id: u64) {
        self.stop(id);
        self.0.times.borrow_mut().retain(|t| t.0 != id);
        self.0.held.borrow_mut().retain(|held| *held != id);
        self.0.shown.retain(|t| t.0 != id);
        self.schedule();
    }

    pub fn clear(&self) {
        let all: Vec<u64> = self.0.times.borrow().iter().map(|t| t.0).collect();
        all.into_iter().rev().for_each(|id| self.dismiss(id));
    }

    /// Those on show, the oldest first.
    pub fn visible(&self) -> Vec<(u64, Toast)> {
        self.0.shown.snapshot().iter().take(self.0.limit).cloned().collect()
    }

    /// How many there are, with those that wait.
    pub fn len(&self) -> usize {
        self.0.shown.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.shown.is_empty()
    }

    /// Stops or goes on with the time of one, while somebody is busy with it.
    pub fn hold(&self, id: u64, held: bool) {
        self.0.held.borrow_mut().retain(|other| *other != id);
        if held {
            self.0.held.borrow_mut().push(id);
            self.stop(id);
        } else {
            self.schedule();
        }
    }

    fn stop(&self, id: u64) {
        let mut times = self.0.times.borrow_mut();
        let Some((_, time)) = times.iter_mut().find(|t| t.0 == id) else { return };
        if let Time::Running(timer, end) = *time {
            clock::cancel(timer);
            *time = Time::Still(Some(end.saturating_sub(clock::now())));
        }
    }

    fn schedule(&self) {
        let held = self.0.held.borrow().clone();
        for (id, time) in self.0.times.borrow_mut().iter_mut().take(self.0.limit) {
            let Time::Still(Some(left)) = *time else { continue };
            if held.contains(id) {
                continue;
            }
            let (id, all): (u64, Weak<State>) = (*id, Rc::downgrade(&self.0));
            let timer = clock::after(left, move || {
                if let Some(all) = all.upgrade() {
                    Toasts(all).dismiss(id);
                }
            });
            *time = Time::Running(timer, clock::now() + left);
        }
    }
}

#[derive(Props)]
pub struct ToasterProps {
    pub toasts: Toasts,
    #[prop(default = "Notifications".into())]
    pub label: Str,
    /// In the page where it stands, instead of over the window.
    #[prop(default)]
    pub inline: bool,
    #[prop(default = Style::NONE)]
    pub style: Style,
}

pub struct ToastLook {
    /// Where they are: a box over the window that lets the pointer through.
    pub area: Style,
    pub toast: Style,
    pub icon: Style,
    pub texts: Style,
    pub text: Style,
    pub detail: Style,
    pub action: Style,
    pub action_text: Style,
    pub close: Style,
    pub close_icon: Style,
    /// In the order of [`Tone::ALL`], added to the toast.
    pub tones: [Style; 5],
}

const CROSS: &str = "M6 6l12 12M18 6L6 18";

fn one(toasts: Toasts, id: u64, toast: Toast, look: &'static ToastLook) -> Template {
    let tone = Tone::ALL.iter().position(|t| *t == toast.tone).unwrap_or(0);
    let held = Rc::new((Cell::new(false), Cell::new(false)));
    let hold = {
        let toasts = toasts.clone();
        move |held: &(Cell<bool>, Cell<bool>)| toasts.hold(id, held.0.get() || held.1.get())
    };
    let (over, focus) = {
        let (a, b) = (held.clone(), held);
        let (hold_a, hold_b) = (hold.clone(), hold);
        (
            Rc::new(move |is: bool| {
                a.0.set(is);
                hold_a(&a);
            }),
            Rc::new(move |is: bool| {
                b.1.set(is);
                hold_b(&b);
            }),
        )
    };
    let (enter, leave, focused, blurred) = (over.clone(), over, focus.clone(), focus);
    let role = if toast.tone == Tone::Danger { Role::Alert } else { Role::Status };
    let action = toast.action.clone();
    let close = toasts.clone();
    template! {
        <box
            role={role} label={toast.text.clone()} style={[look.toast.clone(), look.tones[tone].clone()]}
            on:pointerenter={|_| enter(true)} on:pointerleave={|_| leave(false)}
        >
            {toast.icon.clone().map(|icon| template! { <icon src={icon.clone()} style={look.icon.clone()} /> })}
            <box style={look.texts.clone()}>
                <text style={look.text.clone()}>{toast.text.clone()}</text>
                {(!toast.detail.is_empty()).then(|| template! { <text style={look.detail.clone()}>{toast.detail.clone()}</text> })}
            </box>
            {action.clone().map(|(name, call)| {
                let (toasts, focused, blurred) = (toasts.clone(), focused.clone(), blurred.clone());
                template! {
                    <button
                        label={name.clone()} style={look.action.clone()}
                        on:focus={|_| focused(true)} on:blur={|_| blurred(false)}
                        on:click={|_| { call.call(()); toasts.dismiss(id); }}
                    ><text style={look.action_text.clone()}>{name.clone()}</text></button>
                }
            })}
            {toast.is_closable.then(|| template! {
                <button label="Dismiss" style={look.close.clone()} on:click={|_| close.dismiss(id)}>
                    <icon path={CROSS} stroke={2.0} style={look.close_icon.clone()} />
                </button>
            })}
        </box>
    }
}

const NOTHING: Style = css! { padding: 0; transition: padding 200ms ease; };

fn area(props: Props<ToasterProps>, look: &'static ToastLook) -> Template {
    let all = {
        let props = props.clone();
        move || props.toasts().visible()
    };
    // One in the page stays when the last message goes, which would have no time to leave otherwise.
    let nothing = {
        let props = props.clone();
        move || props.inline() && props.toasts().is_empty()
    };
    let toasts = props.toasts();
    let row = move |(id, toast): (u64, Toast)| one(toasts.clone(), id, toast, look);
    template! {
        <box role="group" label={props.label()} style={[look.area.clone(), props.style(), if nothing() { NOTHING } else { Style::NONE }]}>
            {repeat(all(), |t| t.0, row.clone())}
        </box>
    }
}

/// The messages are at the bottom of the window.
const OVER: Style = css! { display: flex; flex-direction: column; justify-content: flex-end; pointer-events: none; z-index: 10;
padding-top: env(safe-area-inset-top); padding-bottom: env(keyboard-inset-height); };

/// Over the window, or where the toaster stands.
fn placed(props: Props<ToasterProps>, look: &'static ToastLook) -> Template {
    if props.inline() {
        area(props, look)
    } else {
        template! { <layer style={OVER}>{area(props.clone(), look)}</layer> }
    }
}

/// Shows the messages of `toasts`.
pub fn toaster(props: Props<ToasterProps>, look: &'static ToastLook) -> Template {
    template! { {(props.inline() || !props.toasts().is_empty()).then(|| placed(props.clone(), look))} }
}
