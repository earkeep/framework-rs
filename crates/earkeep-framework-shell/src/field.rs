//! The field that iOS writes in.
//!
//! iOS corrects words, composes Chinese and Japanese, takes dictation and pastes only in what does all that a text view
//! does. So there is one of its own over the page, which nobody sees or touches. It has the same text and selection as the
//! input with the focus, and what iOS does to it is done to the input.

use std::cell::{Cell, RefCell};

use earkeep_framework_scene::Rect;
use earkeep_framework_tree::{AroundCaret, Capitals, InputMode, NodeId, Typing, Written};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel},
    sel,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSRange, NSString};
use objc2_ui_kit::{
    NSObjectUIAccessibility, UIColor, UIEditMenuConfiguration, UIEditMenuInteraction, UIEditMenuInteractionDelegate,
    UIEvent, UIInteraction, UIKeyboardType, UIReturnKeyType, UIScrollViewDelegate, UITextAutocapitalizationType,
    UITextAutocorrectionType, UITextInlinePredictionType, UITextInput, UITextInputDelegate, UITextPosition,
    UITextRange, UITextSelectionRect, UITextSpellCheckingType, UITextView, UITextViewDelegate, UIView,
    UIViewAutoresizing,
};

use crate::{
    ios::{Said, say},
    typed::{Stretch, Typed, chars_at, utf16_at},
};

/// What the field is for.
#[derive(Clone, Debug, Default, PartialEq)]
struct Purpose {
    /// `None` is for what is no input and only hears of what is written.
    id: Option<NodeId>,
    is_masked: bool,
    is_multiline: bool,
    typing: Typing,
}

/// Where some of the text is on the page, counted in characters.
type Places = Box<dyn Fn((usize, usize)) -> Option<Rect>>;

fn rect(of: Rect) -> CGRect {
    CGRect::new(CGPoint::new(of.x.into(), of.y.into()), CGSize::new(of.w.max(1.0).into(), of.h.into()))
}

pub struct State {
    purpose: RefCell<Purpose>,
    /// What the page knows, so that nothing is said twice.
    last: RefCell<Typed>,
    /// What the page had around its caret when the field took it over, for what is no input.
    around: RefCell<AroundCaret>,
    /// How much of what was said the page has not heard yet. Until then its text is older than the one here.
    unheard: Cell<usize>,
    /// The page changes the field, and not the person.
    is_told: Cell<bool>,
    caret: Cell<CGRect>,
    places: RefCell<Option<Places>>,
    menu: RefCell<Option<Retained<UIEditMenuInteraction>>>,
    /// Whether something is selected that may be copied, and whether the page writes there.
    offers: Cell<(bool, bool)>,
    listener: RefCell<Option<Retained<Listener>>>,
}

define_class!(
    // SAFETY: a text view may be subclassed, and this has no `Drop`.
    #[unsafe(super(UITextView))]
    #[thread_kind = MainThreadOnly]
    #[name = "EarkeepField"]
    #[ivars = State]
    pub struct Field;

    unsafe impl NSObjectProtocol for Field {}

    impl Field {
        /// Touches are for the page.
        #[unsafe(method(pointInside:withEvent:))]
        fn point_inside(&self, _: CGPoint, _: Option<&UIEvent>) -> bool {
            false
        }
        /// winit only tells of a new size, and after a turn of the phone that comes before the bars are at their new sides.
        /// This lies over all of the window, so it hears of them.
        #[unsafe(method(safeAreaInsetsDidChange))]
        fn bars_changed(&self) {
            // SAFETY: as the text view has it.
            let () = unsafe { msg_send![super(self), safeAreaInsetsDidChange] };
            say(Said::Cover);
        }
        /// Where iOS shows what it suggests: at the caret of the page.
        #[unsafe(method(caretRectForPosition:))]
        fn caret_rect(&self, _: &UITextPosition) -> CGRect {
            self.ivars().caret.get()
        }
        /// iOS has its own idea of where the words are, and marks there what it is about to correct.
        #[unsafe(method(firstRectForRange:))]
        fn first_rect(&self, range: &UITextRange) -> CGRect {
            let (all, text) = (self.beginningOfDocument(), self.text().to_string());
            let at = |to: &UITextPosition| {
                chars_at(&text, self.offsetFromPosition_toPosition(&all, to).max(0) as usize)
            };
            let range = (at(&range.start()), at(&range.end()));
            let place = self.ivars().places.borrow().as_ref().and_then(|places| places(range));
            place.map_or(self.ivars().caret.get(), rect)
        }
        #[unsafe(method_id(selectionRectsForRange:))]
        fn selection_rects(&self, _: &UITextRange) -> Retained<NSArray<UITextSelectionRect>> {
            NSArray::new()
        }
        /// There may be something before the caret that only the page knows.
        #[unsafe(method(deleteBackward))]
        fn delete_backward(&self) {
            let is_page = self.ivars().purpose.borrow().id.is_none();
            if is_page && (self.text().length() == 0 || self.ivars().around.borrow().is_selected) {
                self.say(Said::Key("Backspace"));
            } else {
                // SAFETY: as the text view has it.
                unsafe { msg_send![super(self), deleteBackward] }
            }
        }
        /// Nothing gets out of a password.
        #[unsafe(method(canPerformAction:withSender:))]
        fn can(&self, action: Sel, sender: Option<&AnyObject>) -> bool {
            let (is_masked, is_input) = {
                let purpose = self.ivars().purpose.borrow();
                (purpose.is_masked, purpose.id.is_some())
            };
            // What the page selects by itself is not in here.
            if !is_input && [sel!(copy:), sel!(cut:), sel!(selectAll:)].contains(&action) {
                let (copies, writes) = self.ivars().offers.get();
                let may = action == sel!(selectAll:) || copies && (writes || action == sel!(copy:));
                return may.into();
            }
            let may = !is_masked || [sel!(paste:), sel!(selectAll:)].contains(&action);
            // SAFETY: as the text view has it.
            may && unsafe { msg_send![super(self), canPerformAction: action, withSender: sender] }
        }
        #[unsafe(method(copy:))]
        fn copy(&self, sender: Option<&AnyObject>) {
            if !self.asks_page("c") {
                // SAFETY: as the text view has it.
                unsafe { msg_send![super(self), copy: sender] }
            }
        }
        #[unsafe(method(cut:))]
        fn cut(&self, sender: Option<&AnyObject>) {
            if !self.asks_page("x") {
                // SAFETY: as the text view has it.
                unsafe { msg_send![super(self), cut: sender] }
            }
        }
        #[unsafe(method(selectAll:))]
        fn select_all(&self, sender: Option<&AnyObject>) {
            if !self.asks_page("a") {
                // SAFETY: as the text view has it.
                unsafe { msg_send![super(self), selectAll: sender] }
            }
        }
    }
);

define_class!(
    // SAFETY: it is a plain object, without a `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "EarkeepFieldListener"]
    #[ivars = Cell<CGRect>]
    pub struct Listener;

    unsafe impl NSObjectProtocol for Listener {}
    unsafe impl UIScrollViewDelegate for Listener {}

    unsafe impl UIEditMenuInteractionDelegate for Listener {
        /// The menu leaves what is selected free, and what a finger takes hold of there.
        #[unsafe(method(editMenuInteraction:targetRectForConfiguration:))]
        fn target(&self, _: &UIEditMenuInteraction, _: &UIEditMenuConfiguration) -> CGRect {
            self.ivars().get()
        }
    }

    unsafe impl UITextViewDelegate for Listener {
        #[unsafe(method(textView:shouldChangeTextInRange:replacementText:))]
        fn should_change(&self, view: &UITextView, _: NSRange, text: &NSString) -> bool {
            let key = match &*text.to_string() {
                "\n" => Some("Enter"),
                "\t" => Some("Tab"),
                _ => None,
            };
            // The page decides what they do.
            if let (Some(key), Some(field)) = (key, view.downcast_ref::<Field>()) {
                field.say(Said::Key(key));
            }
            key.is_none()
        }
        #[unsafe(method(textViewDidChange:))]
        fn changed(&self, view: &UITextView) {
            view.downcast_ref::<Field>().into_iter().for_each(Field::changed);
        }
        #[unsafe(method(textViewDidChangeSelection:))]
        fn selected(&self, view: &UITextView) {
            view.downcast_ref::<Field>().into_iter().for_each(Field::changed);
        }
    }
);

const TAG: isize = 0x6561_726b;

/// The field over a window's view. The first call makes it.
pub fn of(view: &UIView) -> Option<Retained<Field>> {
    if let Some(field) = view.viewWithTag(TAG) {
        return field.downcast().ok();
    }
    make(view)
}

/// Has the field over a window's view hold what the input with the focus does.
pub fn follow(
    view: &UIView,
    typing: Typing,
    written: Option<Written>,
    around: Option<AroundCaret>,
    caret: Rect,
    places: impl Fn((usize, usize)) -> Option<Rect> + 'static,
) {
    let Some(field) = of(view) else { return };
    let is_masked = written.as_ref().is_some_and(|w| w.is_masked);
    if field.ivars().purpose.borrow().is_masked == is_masked {
        return field.follow(typing, written, around, caret, places);
    }
    // iOS goes on taking a field for a part of a login once it was one for a password, and corrects nothing in it.
    field.discard();
    if let Some(new) = make(view) {
        new.follow(typing, written, around, caret, places);
    }
}

fn make(view: &UIView) -> Option<Retained<Field>> {
    let main = MainThreadMarker::new()?;
    let state = State {
        purpose: RefCell::default(),
        last: RefCell::default(),
        around: RefCell::default(),
        unheard: Cell::new(0),
        is_told: Cell::new(false),
        caret: Cell::new(CGRect::ZERO),
        places: RefCell::default(),
        menu: RefCell::default(),
        offers: Cell::default(),
        listener: RefCell::default(),
    };
    let field = Field::alloc(main).set_ivars(state);
    // SAFETY: a text view is made so.
    let field: Retained<Field> = unsafe { msg_send![super(field), initWithFrame: view.bounds()] };
    // SAFETY: a plain object is made so.
    let listener: Retained<Listener> =
        unsafe { msg_send![super(Listener::alloc(main).set_ivars(Cell::new(CGRect::ZERO))), init] };
    let nothing = UIColor::clearColor();
    field.setTag(TAG);
    field.setAutoresizingMask(UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight);
    field.setBackgroundColor(Some(&nothing));
    field.setTextColor(Some(&nothing));
    field.setScrollEnabled(false);
    // Also what iOS puts around a selection and a word that it is about to correct.
    field.setAlpha(0.0);
    // A screen reader finds the inputs of the page.
    field.setAccessibilityElementsHidden(true, main);
    field.setIsAccessibilityElement(false, main);
    // What iOS would draw into the text lies elsewhere than in the page.
    field.set(sel!(setSpellCheckingType:), UITextSpellCheckingType::No.0);
    field.set(sel!(setInlinePredictionType:), UITextInlinePredictionType::No.0);
    // SAFETY: on the main thread. The field keeps the listener for as long as it is there itself.
    unsafe {
        field.setTintColor(Some(&nothing));
        field.setDelegate(Some(ProtocolObject::from_ref(&*listener)));
    }
    let menu = UIEditMenuInteraction::initWithDelegate(
        UIEditMenuInteraction::alloc(main),
        Some(ProtocolObject::from_ref(&*listener)),
    );
    field.addInteraction(ProtocolObject::<dyn UIInteraction>::from_ref(&*menu));
    field.ivars().menu.replace(Some(menu));
    field.ivars().listener.replace(Some(listener));
    view.addSubview(&field);
    Some(field)
}

impl Field {
    /// Says how the keyboard is to be. A text view passes it on to another object, which objc2 takes for a method that is
    /// not there. The oldest iOS does not have all of them.
    fn set(&self, what: Sel, value: isize) {
        // SAFETY: anything can be asked this.
        if !unsafe { msg_send![self, respondsToSelector: what] } {
            return;
        }
        type Set = unsafe extern "C-unwind" fn(*const Field, Sel, isize);
        // SAFETY: all of them take one integer, or a `BOOL`, which goes where an integer does, and return nothing.
        unsafe {
            std::mem::transmute::<unsafe extern "C-unwind" fn(), Set>(objc2::ffi::objc_msgSend)(self, what, value)
        }
    }
    /// For what is no input. Returns whether it is.
    fn asks_page(&self, key: &'static str) -> bool {
        let is_page = self.ivars().purpose.borrow().id.is_none();
        if is_page {
            say(Said::Command(key));
        }
        is_page
    }
    fn say(&self, said: Said) {
        self.ivars().unheard.set(self.ivars().unheard.get() + 1);
        say(said);
    }
    /// The page has done one thing that was said.
    pub fn heard(&self) {
        self.ivars().unheard.set(self.ivars().unheard.get().saturating_sub(1));
    }

    fn typed(&self) -> Typed {
        let stretch = |range: NSRange| Stretch { start: range.location, length: range.length };
        let marked = self.markedTextRange().map(|range| {
            let (all, start) = (self.beginningOfDocument(), range.start());
            let offset = |from, to| self.offsetFromPosition_toPosition(from, to).max(0) as usize;
            Stretch { start: offset(&all, &start), length: offset(&start, &range.end()) }
        });
        #[expect(deprecated, reason = "its successor is not in the oldest iOS that apps run on")]
        let selected = stretch(self.selectedRange());
        Typed::new(&self.text().to_string(), selected, marked)
    }

    fn changed(&self) {
        let state = self.ivars();
        if state.is_told.get() {
            return;
        }
        let typed = self.typed();
        let before = state.last.replace(typed.clone());
        if before == typed {
            return;
        }
        let id = state.purpose.borrow().id;
        match id {
            Some(id) => self.say(Said::Typed(id, typed)),
            None => {
                let (gone, gone_after, new) = typed.since(&before.text, &state.around.borrow().after);
                if gone_after > 0 {
                    state.around.borrow_mut().after.clear();
                }
                state.around.borrow_mut().is_selected = false;
                self.say(Said::Written(gone, gone_after, new));
            }
        }
    }

    /// Takes over the input that has the focus, where its caret is, and has the keyboard shown.
    fn follow(
        &self,
        typing: Typing,
        written: Option<Written>,
        around: Option<AroundCaret>,
        caret: Rect,
        places: impl Fn((usize, usize)) -> Option<Rect> + 'static,
    ) {
        let state = self.ivars();
        // Before its window is there and in front, the keyboard would come and write nowhere.
        if !self.window().is_some_and(|window| window.isKeyWindow() && window.windowScene().is_some()) {
            return;
        }
        state.caret.set(rect(caret));
        state.places.replace(Some(Box::new(places)));
        let purpose = Purpose {
            id: written.as_ref().map(|w| w.id),
            is_masked: written.as_ref().is_some_and(|w| w.is_masked),
            is_multiline: written.as_ref().is_some_and(|w| w.is_multiline),
            typing,
        };
        let is_other = *state.purpose.borrow() != purpose || !self.isFirstResponder();
        // Where only the wishes are others, as when the caret of a page goes into code, what was written is still for it.
        let is_elsewhere = state.purpose.borrow().id != purpose.id || !self.isFirstResponder();
        if state.unheard.get() > 0 && !is_elsewhere {
            return;
        }
        state.is_told.set(true);
        if is_other {
            let correction = if purpose.is_masked || !typing.corrects() {
                UITextAutocorrectionType::No
            } else {
                UITextAutocorrectionType::Default
            };
            let capitals = match typing.capitals() {
                _ if purpose.is_masked => UITextAutocapitalizationType::None,
                Capitals::None => UITextAutocapitalizationType::None,
                Capitals::Sentences => UITextAutocapitalizationType::Sentences,
                Capitals::Words => UITextAutocapitalizationType::Words,
                Capitals::Characters => UITextAutocapitalizationType::AllCharacters,
            };
            let keyboard = match typing.mode {
                InputMode::Text | InputMode::Search => UIKeyboardType::Default,
                InputMode::Decimal => UIKeyboardType::DecimalPad,
                InputMode::Signed => UIKeyboardType::NumbersAndPunctuation,
                InputMode::Numeric => UIKeyboardType::NumberPad,
                InputMode::Tel => UIKeyboardType::PhonePad,
                InputMode::Email => UIKeyboardType::EmailAddress,
                InputMode::Url => UIKeyboardType::URL,
            };
            let enter =
                if typing.mode == InputMode::Search { UIReturnKeyType::Search } else { UIReturnKeyType::Default };
            self.set(sel!(setKeyboardType:), keyboard.0);
            self.set(sel!(setReturnKeyType:), enter.0);
            self.set(sel!(setSecureTextEntry:), purpose.is_masked.into());
            self.set(sel!(setAutocorrectionType:), correction.0);
            self.set(sel!(setAutocapitalizationType:), capitals.0);
            state.purpose.replace(purpose);
        }
        match written {
            Some(written) => self.take(&written.text, written.caret, written.is_composing, is_other),
            None => self.take_around(around, is_other),
        }
        if is_other {
            if self.isFirstResponder() {
                self.reloadInputViews();
                self.has_changed();
            } else {
                self.becomeFirstResponder();
            }
        }
        state.is_told.set(false);
    }

    /// What is no input has a caret among words of the page. iOS gets those, or it would take each place for the start of a
    /// sentence, and correct a word that is no longer there.
    fn take_around(&self, around: Option<AroundCaret>, is_other: bool) {
        let Some(around) = around else {
            if is_other {
                self.ivars().around.take();
                self.take("", (0, 0), false, true);
            }
            return;
        };
        let typed = self.typed();
        let is_same = typed.composed.is_some() || typed.is_in_step(&around);
        if is_other || !is_same {
            let at = around.before.chars().count();
            self.take(&format!("{}{}", around.before, around.after), (at, at), false, true);
        }
        if typed.composed.is_none() {
            self.ivars().around.replace(around);
        }
    }

    /// Only changes what is different, since iOS forgets what it was about to correct.
    fn take(&self, text: &str, (anchor, focus): (usize, usize), is_composing: bool, is_other: bool) {
        let caret = (anchor.min(focus), anchor.max(focus));
        let last = self.ivars().last.borrow().clone();
        // The page may have ended what is being composed here.
        let is_same = last.text == text && last.composed.is_some() == is_composing;
        if !is_other && is_same && (is_composing || last.caret == caret) {
            return;
        }
        if is_other || last.text != text || last.composed.is_some() {
            self.setText(Some(&NSString::from_str(text)));
        }
        let [start, end] = [caret.0, caret.1].map(|at| utf16_at(text, at));
        #[expect(deprecated, reason = "its successor is not in the oldest iOS that apps run on")]
        self.setSelectedRange(NSRange::new(start, end - start));
        self.ivars().last.replace(Typed { text: text.into(), caret, composed: None });
    }

    /// iOS chose between small and capital letters by what the field was for before, and does not look again where the text
    /// is the same, as in one empty line after another.
    fn has_changed(&self) {
        let Some(keyboard) = self.inputDelegate() else { return };
        let field: &ProtocolObject<dyn UITextInput> = ProtocolObject::from_ref(&**self);
        keyboard.textWillChange(Some(field));
        keyboard.textDidChange(Some(field));
        keyboard.selectionWillChange(Some(field));
        keyboard.selectionDidChange(Some(field));
    }

    /// Goes away before another one comes, or iOS would leave the keyboard writing here.
    fn discard(&self) {
        self.ivars().is_told.set(true);
        self.setTag(0);
        self.resignFirstResponder();
        self.removeFromSuperview();
    }

    /// Nothing has the focus.
    pub fn leave(&self) {
        self.ivars().is_told.set(true);
        self.resignFirstResponder();
        // winit's own view has the keyboard else, which it takes when nobody has it.
        if let Some(below) = self.superview() {
            below.resignFirstResponder();
        }
        self.setText(None);
        if self.ivars().purpose.take().is_masked {
            // The next input gets another one, for the reason in [`follow`].
            self.discard();
        }
        self.ivars().last.take();
        self.ivars().around.take();
        self.ivars().is_told.set(false);
    }

    /// The caret has gone elsewhere in what is no input, so what was written before is no longer around it.
    pub fn forget(&self) {
        if self.ivars().purpose.borrow().id.is_none() {
            self.ivars().is_told.set(true);
            self.setText(None);
            self.ivars().last.take();
            self.ivars().around.take();
            self.ivars().is_told.set(false);
        }
    }

    /// Cut, copy, paste and what else iOS has for a text, beside a part of the window.
    pub fn show_menu(&self, area: Rect, copies: bool, writes: bool) {
        self.ivars().offers.set((copies, writes));
        let (Some(menu), Some(main)) = (&*self.ivars().menu.borrow(), MainThreadMarker::new()) else { return };
        if let Some(listener) = &*self.ivars().listener.borrow() {
            let [x, y, w, h] = [area.x, area.y, area.w, area.h].map(f64::from);
            listener.ivars().set(CGRect::new(CGPoint::new(x, y), CGSize::new(w, h)));
        }
        let at = area.center();
        let at = CGPoint::new(at.x.into(), at.y.into());
        // SAFETY: there is no identifier that could be of another type.
        let there = unsafe { UIEditMenuConfiguration::configurationWithIdentifier_sourcePoint(None, at, main) };
        menu.presentEditMenuWithConfiguration(&there);
    }
}
