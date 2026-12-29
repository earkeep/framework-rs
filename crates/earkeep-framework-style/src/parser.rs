use crate::{
    lexer::{Tok, lex},
    properties::{LONGHANDS, longhand},
    *,
};

type Result<T, E = ParseError> = std::result::Result<T, E>;
type FindToken<'a> = &'a dyn Fn(&str) -> Option<AnyToken>;

/// The text of a style, one token at a time.
pub struct Tokens<'a> {
    toks: Vec<(Tok, usize)>,
    at: usize,
    token: FindToken<'a>,
}

/// A value that can be read from CSS.
pub trait Parse: Sized {
    fn parse(t: &mut Tokens) -> Result<Self>;
}

/// Reads declarations. `token` says what `$name` is.
pub fn parse(css: &str, token: FindToken) -> Result<Vec<Decl>> {
    let mut t = Tokens { toks: lex(css)?, at: 0, token };
    let decls = block(&mut t, true)?;
    if *t.peek() != Tok::End {
        return t.fail(format!("unexpected {}", t.peek()));
    }
    Ok(decls)
}

impl Tokens<'_> {
    fn peek(&self) -> &Tok {
        &self.toks[self.at].0
    }
    fn next(&mut self) -> Tok {
        let tok = self.peek().clone();
        self.at = (self.at + 1).min(self.toks.len() - 1);
        tok
    }
    fn fail<T>(&self, message: impl Into<String>) -> Result<T> {
        Err(ParseError { at: self.toks[self.at].1, message: message.into() })
    }
    fn fail_at<T>(&self, index: usize, message: impl Into<String>) -> Result<T> {
        Err(ParseError { at: self.toks[index].1, message: message.into() })
    }
    fn eat(&mut self, tok: &Tok) -> bool {
        let found = self.peek() == tok;
        if found {
            self.next();
        }
        found
    }
    fn eat_punct(&mut self, c: char) -> bool {
        self.eat(&Tok::Punct(c))
    }
    fn expect(&mut self, c: char) -> Result<()> {
        if self.eat_punct(c) { Ok(()) } else { self.fail(format!("expected `{c}`, found {}", self.peek())) }
    }
    fn eat_word(&mut self, word: &str) -> bool {
        self.eat(&Tok::Ident(word.into()))
    }
    /// Where a value ends.
    fn done(&self) -> bool {
        matches!(self.peek(), Tok::Punct(';' | '}' | ')') | Tok::End)
    }
    pub(crate) fn keyword<T: Copy>(&mut self, words: &[(&str, T)]) -> Result<T> {
        if let Tok::Ident(word) = self.peek()
            && let Some((_, value)) = words.iter().find(|(w, _)| w == word)
        {
            let value = *value;
            self.next();
            return Ok(value);
        }
        let known = words.iter().map(|(w, _)| *w).collect::<Vec<_>>().join(", ");
        self.fail(format!("expected one of {known}, found {}", self.peek()))
    }
    fn attempt<T: Parse>(&mut self) -> Option<T> {
        let at = self.at;
        T::parse(self).inspect_err(|_| self.at = at).ok()
    }
    fn list<T: Parse>(&mut self) -> Result<Vec<T>> {
        let mut items = vec![T::parse(self)?];
        while self.eat_punct(',') {
            items.push(T::parse(self)?);
        }
        Ok(items)
    }
    fn token<T>(&mut self, want: &str, pick: impl Fn(AnyToken) -> Option<T>) -> Result<T> {
        let Tok::Token(name) = self.peek().clone() else {
            return self.fail(format!("expected {want}, found {}", self.peek()));
        };
        match (self.token)(&name) {
            None => self.fail(format!("there is no token `${name}`")),
            Some(token) => match pick(token) {
                Some(value) => {
                    self.next();
                    Ok(value)
                }
                None => self.fail(format!("`${name}` is not {want}")),
            },
        }
    }
}

fn block(t: &mut Tokens, top: bool) -> Result<Vec<Decl>> {
    let mut decls = Vec::new();
    loop {
        while t.eat_punct(';') {}
        if t.done() {
            return Ok(decls);
        }
        let start = t.at;
        if t.eat_punct('&') {
            t.expect(':')?;
            let state = State::parse(t)?;
            decls.push(Decl::When(state, braces(t)?));
            continue;
        }
        if t.eat_punct('@') {
            let kind = t.next();
            let decl = match &kind {
                Tok::Ident(k) if k == "media" || k == "container" => {
                    let condition = condition(t, k == "container")?;
                    Decl::If(condition, braces(t)?)
                }
                Tok::Ident(k) if k == "starting" && top => Decl::Starting(braces(t)?),
                Tok::Ident(k) if k == "leaving" && top => Decl::Leaving(braces(t)?),
                Tok::Ident(k) if k == "keyframes" && top => keyframes(t)?,
                _ => return t.fail_at(start, "expected @media, @container, @starting, @leaving or @keyframes"),
            };
            decls.push(decl);
            continue;
        }
        let Tok::Ident(name) = t.next() else {
            return t.fail_at(start, format!("expected a property, found {}", t.toks[start].0));
        };
        if !t.eat_punct(':') {
            return t.fail_at(start, format!("expected `{name}: value;`. Only states of the element itself, as in `&:hover {{ … }}`, can be nested"));
        }
        declaration(&name, start, t, &mut decls)?;
        if !t.done() {
            return t.fail(format!("unexpected {} after the value of `{name}`", t.peek()));
        }
        if matches!(t.peek(), Tok::Punct(')')) {
            return t.fail("unexpected `)`");
        }
    }
}

fn braces(t: &mut Tokens) -> Result<Items<Decl>> {
    t.expect('{')?;
    let decls = block(t, false)?;
    t.expect('}')?;
    Ok(decls.into())
}

/// `spin { from { … } 50%, 70% { … } to { … } }`
fn keyframes(t: &mut Tokens) -> Result<Decl> {
    let Tok::Ident(name) = t.next() else {
        return t.fail_at(t.at - 1, "expected the name of the keyframes");
    };
    let mut frames: Vec<Keyframe> = Vec::new();
    t.expect('{')?;
    while !t.eat_punct('}') {
        let mut at = Vec::new();
        loop {
            at.push(match t.next() {
                Tok::Ident(word) if word == "from" => 0.0,
                Tok::Ident(word) if word == "to" => 1.0,
                Tok::Dimension(n, unit) if unit == "%" && (0.0..=100.0).contains(&n) => n / 100.0,
                other => return t.fail_at(t.at - 1, format!("expected `from`, `to` or a percentage, found {other}")),
            });
            if !t.eat_punct(',') {
                break;
            }
        }
        let start = t.at;
        let (mut timing, mut decls) = (None, Vec::new());
        for decl in braces(t)?.iter() {
            match decl {
                Decl::AnimationPart(AnimationPart::Timings(all)) => timing = all.first().cloned(),
                decl if decl.channel().is_some() => decls.push(decl.clone()),
                _ => return t.fail_at(start, "a keyframe takes only properties that can change bit by bit, such as `opacity`, `transform` or `height`"),
            }
        }
        frames.extend(at.into_iter().map(|at| Keyframe { at, timing: timing.clone(), decls: decls.clone().into() }));
    }
    frames.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(Decl::Keyframes(name.into(), frames.into()))
}

fn condition(t: &mut Tokens, container: bool) -> Result<Condition> {
    let mut all = Vec::new();
    loop {
        t.expect('(')?;
        let start = t.at;
        let Tok::Ident(name) = t.next() else { return t.fail_at(start, "expected a feature such as `width`") };
        let px = |t: &mut Tokens| match Length::parse(t)? {
            Length::Px(v) => Ok(v),
            _ => t.fail_at(t.at - 1, "a condition takes a length in px"),
        };
        all.push(match (name.as_str(), t.next()) {
            ("min-width", Tok::Punct(':')) => Feature::MinWidth(px(t)?),
            ("max-width", Tok::Punct(':')) => Feature::MaxWidth(px(t)?),
            ("min-height", Tok::Punct(':')) => Feature::MinHeight(px(t)?),
            ("max-height", Tok::Punct(':')) => Feature::MaxHeight(px(t)?),
            ("width", Tok::AtLeast) => Feature::MinWidth(px(t)?),
            ("width", Tok::AtMost) => Feature::MaxWidth(px(t)?),
            ("width", Tok::Punct('<')) => Feature::UnderWidth(px(t)?),
            ("height", Tok::AtLeast) => Feature::MinHeight(px(t)?),
            ("height", Tok::AtMost) => Feature::MaxHeight(px(t)?),
            ("height", Tok::Punct('<')) => Feature::UnderHeight(px(t)?),
            ("prefers-color-scheme", Tok::Punct(':')) if !container => {
                Feature::Dark(t.keyword(&[("dark", true), ("light", false)])?)
            }
            ("prefers-reduced-motion", Tok::Punct(':')) if !container => {
                Feature::ReducedMotion(t.keyword(&[("reduce", true), ("no-preference", false)])?)
            }
            ("prefers-reduced-transparency", Tok::Punct(':')) if !container => {
                Feature::ReducedTransparency(t.keyword(&[("reduce", true), ("no-preference", false)])?)
            }
            _ => return t.fail_at(start, format!("cannot ask about `{name}` in this way")),
        });
        t.expect(')')?;
        if !t.eat_word("and") {
            return Ok(Condition { container, all: all.into() });
        }
    }
}

/// One value for all four sides, or two, three or four, as in CSS.
fn sides<T: Parse + Clone>(t: &mut Tokens) -> Result<[T; 4]> {
    let mut v = vec![T::parse(t)?];
    while v.len() < 4 && !t.done() && *t.peek() != Tok::Punct('/') {
        v.push(T::parse(t)?);
    }
    let pick = |i: usize| v.get(i).cloned();
    let top = v[0].clone();
    let right = pick(1).unwrap_or_else(|| top.clone());
    let bottom = pick(2).unwrap_or_else(|| top.clone());
    let left = pick(3).unwrap_or_else(|| right.clone());
    Ok([top, right, bottom, left])
}

fn pair<T: Parse + Clone>(t: &mut Tokens) -> Result<[T; 2]> {
    let first = T::parse(t)?;
    let second = if t.done() { first.clone() } else { T::parse(t)? };
    Ok([first, second])
}

fn declaration(name: &str, start: usize, t: &mut Tokens, out: &mut Vec<Decl>) -> Result<()> {
    use Decl as D;
    match name {
        "margin" => {
            let [a, b, c, d] = sides(t)?;
            out.extend([D::MarginTop(a), D::MarginRight(b), D::MarginBottom(c), D::MarginLeft(d)]);
        }
        "margin-inline" => {
            let [a, b] = pair(t)?;
            out.extend([D::MarginLeft(a), D::MarginRight(b)]);
        }
        "margin-block" => {
            let [a, b] = pair(t)?;
            out.extend([D::MarginTop(a), D::MarginBottom(b)]);
        }
        "padding" => {
            let [a, b, c, d] = sides(t)?;
            out.extend([D::PaddingTop(a), D::PaddingRight(b), D::PaddingBottom(c), D::PaddingLeft(d)]);
        }
        "padding-inline" => {
            let [a, b] = pair(t)?;
            out.extend([D::PaddingLeft(a), D::PaddingRight(b)]);
        }
        "padding-block" => {
            let [a, b] = pair(t)?;
            out.extend([D::PaddingTop(a), D::PaddingBottom(b)]);
        }
        "inset" => {
            let [a, b, c, d] = sides(t)?;
            out.extend([D::Top(a), D::Right(b), D::Bottom(c), D::Left(d)]);
        }
        "border-width" => {
            let [a, b, c, d] = sides(t)?;
            out.extend([D::BorderTopWidth(a), D::BorderRightWidth(b), D::BorderBottomWidth(c), D::BorderLeftWidth(d)]);
        }
        "border-color" => {
            let [a, b, c, d] = sides::<Paint>(t)?.map(Some);
            out.extend([D::BorderTopColor(a), D::BorderRightColor(b), D::BorderBottomColor(c), D::BorderLeftColor(d)]);
        }
        "border" => {
            let (w, c) = line(t)?;
            let c = c.map(|(c, _)| c);
            out.extend([D::BorderTopWidth(w.clone()), D::BorderRightWidth(w.clone())]);
            out.extend([D::BorderBottomWidth(w.clone()), D::BorderLeftWidth(w)]);
            out.extend([D::BorderTopColor(c.clone()), D::BorderRightColor(c.clone())]);
            out.extend([D::BorderBottomColor(c.clone()), D::BorderLeftColor(c)]);
        }
        "border-top" | "border-right" | "border-bottom" | "border-left" => {
            let (w, c) = line(t)?;
            let c = c.map(|(c, _)| c);
            out.extend(match name {
                "border-top" => [D::BorderTopWidth(w), D::BorderTopColor(c)],
                "border-right" => [D::BorderRightWidth(w), D::BorderRightColor(c)],
                "border-bottom" => [D::BorderBottomWidth(w), D::BorderBottomColor(c)],
                _ => [D::BorderLeftWidth(w), D::BorderLeftColor(c)],
            });
        }
        "outline" => {
            let (w, c) = line(t)?;
            out.push(D::OutlineWidth(w));
            out.extend(c.map(|(c, _)| D::OutlineColor(c)));
        }
        "border-radius" => {
            let [a, b, c, d] = sides(t)?;
            out.extend([D::RadiusTopLeft(a), D::RadiusTopRight(b), D::RadiusBottomRight(c), D::RadiusBottomLeft(d)]);
        }
        "gap" => {
            let [a, b] = pair(t)?;
            out.extend([D::RowGap(a), D::ColumnGap(b)]);
        }
        "overflow" => {
            let [a, b] = pair(t)?;
            out.extend([D::OverflowX(a), D::OverflowY(b)]);
        }
        "place-items" => {
            let [a, b] = pair(t)?;
            out.extend([D::AlignItems(a), D::JustifyItems(b)]);
        }
        "place-self" => {
            let [a, b] = pair(t)?;
            out.extend([D::AlignSelf(a), D::JustifySelf(b)]);
        }
        "place-content" => {
            let [a, b] = pair(t)?;
            out.extend([D::AlignContent(a), D::JustifyContent(b)]);
        }
        "flex" => {
            let (grow, shrink, basis) = if t.eat_word("none") {
                (0.0, 0.0, Length::Auto)
            } else if t.eat_word("auto") {
                (1.0, 1.0, Length::Auto)
            } else {
                // A bare number is grow, and then the basis is 0 and not auto.
                match t.attempt::<f32>() {
                    Some(grow) => {
                        let shrink = t.attempt::<f32>().unwrap_or(1.0);
                        (grow, shrink, if t.done() { Length::Percent(0.0) } else { Length::parse(t)? })
                    }
                    None => (1.0, 1.0, Length::parse(t)?),
                }
            };
            out.extend([D::FlexGrow(grow), D::FlexShrink(shrink), D::FlexBasis(basis)]);
        }
        "flex-flow" => {
            while !t.done() {
                match t.attempt() {
                    Some(direction) => out.push(D::FlexDirection(direction)),
                    None => out.push(D::FlexWrap(FlexWrap::parse(t)?)),
                }
            }
        }
        "grid-row" | "grid-column" => {
            let a = GridLine::parse(t)?;
            let b = if t.eat_punct('/') { GridLine::parse(t)? } else { mirrored(&a) };
            out.extend(if name == "grid-row" {
                [D::GridRowStart(a), D::GridRowEnd(b)]
            } else {
                [D::GridColumnStart(a), D::GridColumnEnd(b)]
            });
        }
        "grid-area" => {
            let row = GridLine::parse(t)?;
            let mut rest = Vec::new();
            while t.eat_punct('/') {
                rest.push(GridLine::parse(t)?);
            }
            let column = rest.first().cloned().unwrap_or_else(|| mirrored(&row));
            let row_end = rest.get(1).cloned().unwrap_or_else(|| mirrored(&row));
            let column_end = rest.get(2).cloned().unwrap_or_else(|| mirrored(&column));
            out.extend([D::GridRowStart(row), D::GridColumnStart(column)]);
            out.extend([D::GridRowEnd(row_end), D::GridColumnEnd(column_end)]);
        }
        "transition-property" => {
            let all = if t.eat_word("none") { vec![] } else { t.list()? };
            out.push(D::TransitionPart(TransitionPart::Properties(all.into())));
        }
        "transition-duration" => out.push(D::TransitionPart(TransitionPart::Durations(times(t)?))),
        "transition-delay" => out.push(D::TransitionPart(TransitionPart::Delays(times(t)?))),
        "transition-timing-function" => {
            out.push(D::TransitionPart(TransitionPart::Timings(t.list()?.into())));
        }
        "animation-name" => {
            let mut all: Vec<Str> = Vec::new();
            while !t.done() {
                match t.next() {
                    Tok::Ident(name) => all.push(if name == "none" { "" } else { &*name }.into()),
                    other => return t.fail_at(t.at - 1, format!("expected the name of keyframes, found {other}")),
                }
                t.eat_punct(',');
            }
            out.push(D::AnimationPart(AnimationPart::Names(all.into())));
        }
        "animation-duration" => out.push(D::AnimationPart(AnimationPart::Durations(times(t)?))),
        "animation-delay" => out.push(D::AnimationPart(AnimationPart::Delays(times(t)?))),
        "animation-timing-function" => out.push(D::AnimationPart(AnimationPart::Timings(t.list()?.into()))),
        "animation-iteration-count" => out.push(D::AnimationPart(AnimationPart::Counts(t.list()?.into()))),
        "animation-direction" => out.push(D::AnimationPart(AnimationPart::Directions(t.list()?.into()))),
        "animation-fill-mode" => out.push(D::AnimationPart(AnimationPart::Fills(t.list()?.into()))),
        "animation-play-state" => out.push(D::AnimationPart(AnimationPart::States(t.list()?.into()))),
        "background-color" => out.push(D::Background(Background::Color(Paint::parse(t)?))),
        "font-weight" => {
            let named = t.attempt::<f32>();
            out.push(D::FontWeight(match named {
                Some(weight) => weight,
                None => t.keyword(&[("normal", 400.0), ("bold", 700.0)])?,
            }));
        }
        _ => match longhand(name, t) {
            Some(decl) => out.push(decl?),
            None => {
                let guess = closest(name).map(|p| format!(". Did you mean `{p}`?")).unwrap_or_default();
                return t.fail_at(start, format!("there is no property `{name}`{guess}"));
            }
        },
    }
    Ok(())
}

/// A name for the start of an area also names its end; a number leaves the end open.
fn mirrored(line: &GridLine) -> GridLine {
    if let GridLine::Area(_) = line { line.clone() } else { GridLine::Auto }
}

/// `1px solid $border`, in any order.
fn line(t: &mut Tokens) -> Result<(Length, Option<(Paint, ())>)> {
    let (mut width, mut color) = (Length::Px(0.0), None);
    let mut any = false;
    if t.eat_word("none") {
        return Ok((width, None));
    }
    while !t.done() {
        any = true;
        if t.eat_word("solid") {
            continue;
        }
        if let Tok::Ident(style) = t.peek()
            && ["dashed", "dotted", "double"].contains(&style.as_str())
        {
            return t.fail(format!("`{style}` lines are not supported yet, only `solid`"));
        }
        match t.attempt::<Length>() {
            Some(length) => width = length,
            None => color = Some((Paint::parse(t)?, ())),
        }
    }
    if any { Ok((width, color)) } else { t.fail("expected a line such as `1px solid $border`") }
}

const SHORTHANDS: &[&str] = &[
    "margin",
    "margin-inline",
    "margin-block",
    "padding",
    "padding-inline",
    "padding-block",
    "inset",
    "border",
    "border-width",
    "border-color",
    "border-top",
    "border-right",
    "border-bottom",
    "border-left",
    "outline",
    "border-radius",
    "gap",
    "overflow",
    "place-items",
    "place-self",
    "place-content",
    "flex",
    "flex-flow",
    "grid-row",
    "grid-column",
    "grid-area",
    "background-color",
    "transition-property",
    "transition-duration",
    "transition-delay",
    "transition-timing-function",
    "animation-name",
    "animation-duration",
    "animation-delay",
    "animation-timing-function",
    "animation-iteration-count",
    "animation-direction",
    "animation-fill-mode",
    "animation-play-state",
];

fn closest(name: &str) -> Option<&'static str> {
    let distance = |a: &str, b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, x) in a.chars().enumerate() {
            let mut diagonal = std::mem::replace(&mut row[0], i + 1);
            for (j, y) in b.iter().enumerate() {
                let cost = diagonal + usize::from(x != *y);
                diagonal = row[j + 1];
                row[j + 1] = cost.min(row[j] + 1).min(diagonal + 1);
            }
        }
        row[b.len()]
    };
    let all = LONGHANDS.iter().chain(SHORTHANDS).copied();
    all.map(|p| (distance(name, p), p)).min().filter(|(d, _)| *d <= 3).map(|(_, p)| p)
}

impl Parse for f32 {
    fn parse(t: &mut Tokens) -> Result<Self> {
        match *t.peek() {
            Tok::Number(n) => {
                t.next();
                Ok(n)
            }
            _ => t.fail(format!("expected a number, found {}", t.peek())),
        }
    }
}
impl Parse for i32 {
    fn parse(t: &mut Tokens) -> Result<Self> {
        match *t.peek() {
            Tok::Number(n) if n.fract() == 0.0 => {
                t.next();
                Ok(n as i32)
            }
            _ => t.fail(format!("expected a whole number, found {}", t.peek())),
        }
    }
}
/// `aspect-ratio: 16 / 9` or `auto`
impl Parse for Option<f32> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("auto") {
            return Ok(None);
        }
        let width = f32::parse(t)?;
        Ok(Some(if t.eat_punct('/') { width / f32::parse(t)? } else { width }))
    }
}
/// A colour that defaults to the text's: `currentColor`
impl Parse for Option<ScrollbarColors> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("auto") {
            return Ok(None);
        }
        Ok(Some(ScrollbarColors { thumb: Paint::parse(t)?, track: Paint::parse(t)? }))
    }
}
impl Parse for Option<Paint> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("currentColor") || t.eat_word("currentcolor") { Ok(None) } else { Paint::parse(t).map(Some) }
    }
}

fn env(t: &mut Tokens, least: f32) -> Result<Length> {
    if !matches!(t.peek(), Tok::Function(name) if name == "env") {
        return t.fail(format!("expected `env()`, found {}", t.peek()));
    }
    t.next();
    let of = Env::parse(t)?;
    t.expect(')')?;
    Ok(Length::Env(of, least))
}

impl Parse for Length {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let tok = t.peek().clone();
        let length = match &tok {
            Tok::Number(0.0) => Length::ZERO,
            Tok::Dimension(n, unit) => match unit.as_str() {
                "px" => Length::Px(*n),
                "%" => Length::Percent(n / 100.0),
                "em" => Length::Em(*n),
                "vw" => Length::Vw(n / 100.0),
                "vh" => Length::Vh(n / 100.0),
                "rem" => return t.fail("there is no `rem`: a window has a text scale that applies to every font size"),
                _ => return t.fail(format!("unknown unit `{unit}`")),
            },
            Tok::Number(n) => return t.fail(format!("`{n}` needs a unit, as in `{n}px`")),
            Tok::Ident(word) => match word.as_str() {
                "auto" => Length::Auto,
                "none" => Length::None,
                "min-content" => Length::MinContent,
                "max-content" => Length::MaxContent,
                "fit-content" => Length::FitContent,
                _ => return t.fail(format!("expected a length, found {tok}")),
            },
            Tok::Function(name) if name == "em" => {
                t.next();
                let n = f32::parse(t)?;
                t.expect(')')?;
                return Ok(Length::Em(n));
            }
            Tok::Function(name) if name == "env" => return env(t, 0.0),
            Tok::Function(name) if name == "max" => {
                t.next();
                let least = match *t.peek() {
                    Tok::Number(0.0) => 0.0,
                    Tok::Dimension(n, ref unit) if unit == "px" => n,
                    _ => {
                        return t.fail(
                            "`max()` takes pixels and then `env()`, as in `max(16px, env(titlebar-inset-left))`",
                        );
                    }
                };
                t.next();
                t.expect(',')?;
                let length = env(t, least)?;
                t.expect(')')?;
                return Ok(length);
            }
            Tok::Function(name) if name == "calc" => return t.fail("`calc()` is not supported yet"),
            Tok::Token(_) => {
                return t
                    .token("a length", |a| if let AnyToken::Length(l) = a { Some(Length::Token(l)) } else { None });
            }
            _ => return t.fail(format!("expected a length, found {tok}")),
        };
        t.next();
        Ok(length)
    }
}

impl Parse for Color {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let tok = t.peek().clone();
        let hex = |hex: &str| {
            let n = u32::from_str_radix(hex, 16).ok()?;
            let double = |shift: u32| ((n >> shift) & 0xf) * 0x11;
            Some(Color::hex(match hex.len() {
                3 => double(8) << 24 | double(4) << 16 | double(0) << 8 | 0xff,
                4 => double(12) << 24 | double(8) << 16 | double(4) << 8 | double(0),
                6 => n << 8 | 0xff,
                8 => n,
                _ => return None,
            }))
        };
        let color = match &tok {
            Tok::Hash(h) => hex(h),
            // `"#0b1020"`, since Rust reads `0b1020` as a broken binary number.
            Tok::Text(s) => s.strip_prefix('#').and_then(hex),
            Tok::Ident(word) => match word.as_str() {
                "transparent" => Some(Color::TRANSPARENT),
                "black" => Some(Color::BLACK),
                "white" => Some(Color::WHITE),
                _ => None,
            },
            Tok::Function(name) if name == "rgb" || name == "rgba" => {
                t.next();
                let mut v = [0.0, 0.0, 0.0, 1.0f32];
                for (i, slot) in v.iter_mut().enumerate() {
                    if *t.peek() == Tok::Punct(')') && i == 3 {
                        break;
                    }
                    if i > 0 {
                        let _ = t.eat_punct(',') || t.eat_punct('/');
                    }
                    *slot = match t.next() {
                        Tok::Number(n) => n,
                        Tok::Dimension(n, u) if u == "%" => n / 100.0 * if i < 3 { 255.0 } else { 1.0 },
                        other => return t.fail_at(t.at - 1, format!("expected a number, found {other}")),
                    };
                }
                t.expect(')')?;
                let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
                return Ok(Color { r: byte(v[0]), g: byte(v[1]), b: byte(v[2]), a: byte(v[3] * 255.0) });
            }
            _ => None,
        };
        match color {
            Some(color) => {
                t.next();
                Ok(color)
            }
            None => t.fail(format!(
                "expected a colour, found {tok}. Most colour names are left out: use `#rrggbb` or a token"
            )),
        }
    }
}

impl Parse for Paint {
    fn parse(t: &mut Tokens) -> Result<Self> {
        match t.peek().clone() {
            Tok::Token(_) => {
                t.token("a colour", |a| if let AnyToken::Color(c) = a { Some(Paint::Token(c)) } else { None })
            }
            Tok::Function(name) if name == "color-mix" => {
                t.next();
                if !(t.eat_word("in") && t.eat_word("srgb") && t.eat_punct(',')) {
                    return t.fail("expected `in srgb,`");
                }
                let part = |t: &mut Tokens| -> Result<(Paint, Option<f32>)> {
                    let paint = Paint::parse(t)?;
                    let share = match *t.peek() {
                        Tok::Dimension(n, ref u) if u == "%" => Some(n / 100.0),
                        _ => None,
                    };
                    if share.is_some() {
                        t.next();
                    }
                    Ok((paint, share))
                };
                let (first, a) = part(t)?;
                t.expect(',')?;
                let (second, b) = part(t)?;
                t.expect(')')?;
                let share = b.or(a.map(|a| 1.0 - a)).unwrap_or(0.5);
                Ok(Paint::Mix(vec![first, second].into(), share))
            }
            _ => Color::parse(t).map(Paint::Fixed),
        }
    }
}

impl Parse for Family {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if let Tok::Token(_) = t.peek() {
            return t
                .token("a font family", |a| if let AnyToken::Family(f) = a { Some(Family::Token(f)) } else { None });
        }
        let mut list = String::new();
        while !t.done() {
            match t.next() {
                Tok::Text(s) => list.push_str(&format!("\"{s}\"")),
                Tok::Ident(s) => {
                    if !list.is_empty() && !list.ends_with(", ") {
                        list.push(' ');
                    }
                    list.push_str(&s);
                }
                Tok::Punct(',') => list.push_str(", "),
                other => return t.fail_at(t.at - 1, format!("expected a font family, found {other}")),
            }
        }
        if list.is_empty() { t.fail("expected a font family") } else { Ok(Family::List(list.into())) }
    }
}

impl Parse for LineHeight {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("normal") {
            return Ok(LineHeight::Normal);
        }
        match t.attempt::<f32>() {
            Some(times) => Ok(LineHeight::Times(times)),
            None => Length::parse(t).map(LineHeight::Fixed),
        }
    }
}

impl Parse for Breadth {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if let Tok::Dimension(n, unit) = t.peek()
            && unit == "fr"
        {
            let n = *n;
            t.next();
            return Ok(Breadth::Fr(n));
        }
        Length::parse(t).map(Breadth::Fixed)
    }
}
impl Parse for Track {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat(&Tok::Function("minmax".into())) {
            let min = Breadth::parse(t)?;
            t.expect(',')?;
            let max = Breadth::parse(t)?;
            t.expect(')')?;
            return Ok(Track::MinMax(min, max));
        }
        if t.eat(&Tok::Function("fit-content".into())) {
            let limit = Length::parse(t)?;
            t.expect(')')?;
            return Ok(Track::FitContent(limit));
        }
        Breadth::parse(t).map(Track::Single)
    }
}
impl Parse for TrackItem {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if !t.eat(&Tok::Function("repeat".into())) {
            return Track::parse(t).map(TrackItem::One);
        }
        let count = match t.next() {
            Tok::Number(n) if n >= 1.0 => Repeat::Count(n as u16),
            Tok::Ident(w) if w == "auto-fill" => Repeat::AutoFill,
            Tok::Ident(w) if w == "auto-fit" => Repeat::AutoFit,
            other => return t.fail_at(t.at - 1, format!("expected a count, auto-fill or auto-fit, found {other}")),
        };
        t.expect(',')?;
        let tracks: Items<Track> = Parse::parse(t)?;
        t.expect(')')?;
        Ok(TrackItem::Repeat(count, tracks))
    }
}
fn until_done<T: Parse>(t: &mut Tokens) -> Result<Items<T>> {
    let mut items = Vec::new();
    if t.eat_word("none") {
        return Ok(items.into());
    }
    while !t.done() {
        items.push(T::parse(t)?);
    }
    if items.is_empty() { t.fail("expected a value") } else { Ok(items.into()) }
}
impl Parse for Items<Track> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        until_done(t)
    }
}
impl Parse for Items<TrackItem> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        until_done(t)
    }
}
impl Parse for Items<TransformOp> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        until_done(t)
    }
}
/// `"side head" "side main"`
impl Parse for Items<Str> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let mut rows: Vec<Str> = Vec::new();
        while let Tok::Text(row) = t.peek().clone() {
            let cells = |r: &str| r.split_whitespace().count();
            if rows.first().is_some_and(|first| cells(first) != cells(&row)) {
                return t.fail("every row needs the same number of cells");
            }
            t.next();
            rows.push(row.into());
        }
        if rows.is_empty() && !t.eat_word("none") {
            return t.fail("expected rows such as \"side main\"");
        }
        Ok(rows.into())
    }
}
impl Parse for GridLine {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("auto") {
            return Ok(GridLine::Auto);
        }
        if t.eat_word("span") {
            let n = i32::parse(t)?;
            return Ok(GridLine::Span(n.max(1) as u16));
        }
        if let Tok::Ident(name) = t.peek().clone() {
            t.next();
            return Ok(GridLine::Area(name.into()));
        }
        match i32::parse(t)? {
            0 => t.fail_at(t.at - 1, "grid lines count from 1, or from -1 at the end"),
            n => Ok(GridLine::Line(n as i16)),
        }
    }
}

impl Parse for Shadow {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let (mut lengths, mut color, mut inset) = (Vec::new(), None, false);
        while !t.done() && *t.peek() != Tok::Punct(',') {
            if t.eat_word("inset") {
                inset = true;
            } else if let Some(length) = t.attempt::<Length>() {
                lengths.push(length);
            } else {
                color = Some(Paint::parse(t)?);
            }
        }
        if !(2..=4).contains(&lengths.len()) {
            return t.fail("a shadow takes x, y, and then optionally blur and spread");
        }
        let mut lengths = lengths.into_iter();
        let mut next = || lengths.next().unwrap_or(Length::ZERO);
        Ok(Shadow {
            x: next(),
            y: next(),
            blur: next(),
            spread: next(),
            color: color.unwrap_or(Paint::Token(token::shadow)),
            inset,
        })
    }
}
impl Parse for Items<Shadow> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("none") { Ok(vec![].into()) } else { t.list().map(Into::into) }
    }
}

/// A number that is not negative, or a percentage.
fn amount(t: &mut Tokens) -> Result<f32> {
    let index = t.at;
    match t.next() {
        Tok::Number(n) if n >= 0.0 => Ok(n),
        Tok::Dimension(n, unit) if unit == "%" && n >= 0.0 => Ok(n / 100.0),
        other => t.fail_at(index, format!("expected an amount such as `1.8` or `180%`, found {other}")),
    }
}

impl Parse for Filter {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let index = t.at;
        let Tok::Function(name) = t.next() else {
            return t.fail_at(index, "expected blur(), saturate() or brightness()");
        };
        let filter = match name.as_str() {
            "blur" => {
                let at = t.at;
                let radius = Length::parse(t)?;
                match radius {
                    Length::Px(v) if v >= 0.0 => {}
                    Length::Em(v) if v >= 0.0 => {}
                    Length::Token(_) => {}
                    _ => return t.fail_at(at, "blur() takes a length that is not negative, such as `20px`"),
                }
                Filter::Blur(radius)
            }
            "saturate" => Filter::Saturate(amount(t)?),
            "brightness" => Filter::Brightness(amount(t)?),
            _ => {
                return t
                    .fail_at(index, format!("there is no filter `{name}()` yet: blur(), saturate() and brightness()"));
            }
        };
        t.expect(')')?;
        Ok(filter)
    }
}
impl Parse for Items<Filter> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        until_done(t)
    }
}
/// `refraction(16px) rim(0.6)`, one of the two, or `none`
impl Parse for Glass {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let mut glass = Glass::NONE;
        if t.eat_word("none") {
            return Ok(glass);
        }
        let mut any = false;
        while !t.done() {
            any = true;
            if t.eat(&Tok::Function("refraction".into())) {
                glass.refraction = Length::parse(t)?;
            } else if t.eat(&Tok::Function("rim".into())) {
                glass.rim = amount(t)?;
            } else {
                return t.fail(format!("expected refraction() or rim(), found {}", t.peek()));
            }
            t.expect(')')?;
        }
        if any { Ok(glass) } else { t.fail("expected `none`, refraction() or rim()") }
    }
}

fn angle(t: &mut Tokens) -> Result<f32> {
    match t.next() {
        Tok::Dimension(n, unit) if unit == "deg" => Ok(n.to_radians()),
        Tok::Dimension(n, unit) if unit == "turn" => Ok(n * std::f32::consts::TAU),
        Tok::Dimension(n, unit) if unit == "rad" => Ok(n),
        Tok::Number(0.0) => Ok(0.0),
        other => t.fail_at(t.at - 1, format!("expected an angle such as `45deg`, found {other}")),
    }
}

impl Parse for Background {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("none") {
            return Ok(Background::None);
        }
        if !t.eat(&Tok::Function("linear-gradient".into())) {
            return Paint::parse(t).map(Background::Color);
        }
        let mut direction = std::f32::consts::PI;
        if t.eat_word("to") {
            let side = t.keyword(&[("top", 0.0f32), ("right", 90.0), ("bottom", 180.0), ("left", 270.0)])?;
            direction = side.to_radians();
            t.expect(',')?;
        } else if matches!(t.peek(), Tok::Dimension(..)) {
            direction = angle(t)?;
            t.expect(',')?;
        }
        let start = t.at;
        let stops = t.list::<Stop>()?;
        if !(2..=4).contains(&stops.len()) {
            return t.fail_at(start, "a gradient takes two to four colours");
        }
        t.expect(')')?;
        Ok(Background::Linear(direction, stops.into()))
    }
}
impl Parse for Stop {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let color = Paint::parse(t)?;
        let at = match *t.peek() {
            Tok::Dimension(n, ref u) if u == "%" => Some(n / 100.0),
            _ => None,
        };
        if at.is_some() {
            t.next();
        }
        Ok(Stop { color, at })
    }
}

impl Parse for TransformOp {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let Tok::Function(name) = t.next() else {
            return t.fail_at(t.at - 1, "expected translate(), scale() or rotate()");
        };
        let op = match name.as_str() {
            "translate" => {
                let x = Length::parse(t)?;
                TransformOp::Translate(x, if t.eat_punct(',') { Length::parse(t)? } else { Length::ZERO })
            }
            "translatex" => TransformOp::Translate(Length::parse(t)?, Length::ZERO),
            "translatey" => TransformOp::Translate(Length::ZERO, Length::parse(t)?),
            "scale" => {
                let x = f32::parse(t)?;
                TransformOp::Scale(x, if t.eat_punct(',') { f32::parse(t)? } else { x })
            }
            "rotate" => TransformOp::Rotate(angle(t)?),
            _ => return t.fail_at(t.at - 1, format!("there is no transform `{name}()`")),
        };
        t.expect(')')?;
        Ok(op)
    }
}

/// `120ms` or `0.12s`, in seconds.
fn time(t: &mut Tokens) -> Result<f32> {
    let seconds = match t.peek() {
        Tok::Dimension(n, unit) if unit == "ms" => n / 1000.0,
        Tok::Dimension(n, unit) if unit == "s" => *n,
        other => return t.fail(format!("expected a time such as `120ms`, found {other}")),
    };
    t.next();
    Ok(seconds)
}
fn times(t: &mut Tokens) -> Result<Items<f32>> {
    let mut all = vec![time(t)?];
    while t.eat_punct(',') {
        all.push(time(t)?);
    }
    Ok(all.into())
}

impl Parse for Timing {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let timing = match t.peek().clone() {
            Tok::Ident(word) => {
                let known = [
                    ("linear", Timing::LINEAR),
                    ("ease", Timing::EASE),
                    ("ease-in", Timing::EASE_IN),
                    ("ease-out", Timing::EASE_OUT),
                    ("ease-in-out", Timing::EASE_IN_OUT),
                    ("step-start", Timing::Steps(1, Jump::Start)),
                    ("step-end", Timing::Steps(1, Jump::End)),
                ];
                match known.into_iter().find(|(name, _)| *name == word) {
                    Some((_, timing)) => timing,
                    None => return t.fail(format!("expected a timing function such as `ease-out`, found `{word}`")),
                }
            }
            Tok::Function(name) if name == "cubic-bezier" => {
                t.next();
                let mut v = [0.0; 4];
                for (i, slot) in v.iter_mut().enumerate() {
                    if i > 0 {
                        t.expect(',')?;
                    }
                    *slot = f32::parse(t)?;
                }
                if !(0.0..=1.0).contains(&v[0]) || !(0.0..=1.0).contains(&v[2]) {
                    return t.fail("the first and the third number of `cubic-bezier()` go from 0 to 1");
                }
                Timing::Bezier(v[0], v[1], v[2], v[3])
            }
            Tok::Function(name) if name == "steps" => {
                t.next();
                let n = i32::parse(t)?.clamp(1, u16::MAX.into()) as u16;
                Timing::Steps(n, if t.eat_punct(',') { Jump::parse(t)? } else { Jump::End })
            }
            Tok::Function(name) if name == "linear" => {
                t.next();
                linear(t)?
            }
            other => return t.fail(format!("expected a timing function such as `ease-out`, found {other}")),
        };
        // The word itself, or the bracket at the end.
        t.next();
        Ok(timing)
    }
}

/// The points in `linear(0, 0.8 30%, 1)`. Those without a time are spread between their neighbours.
fn linear(t: &mut Tokens) -> Result<Timing> {
    let mut points: Vec<(f32, Option<f32>)> = Vec::new();
    loop {
        let value = f32::parse(t)?;
        let mut any = false;
        while let Tok::Dimension(n, unit) = t.peek()
            && unit == "%"
        {
            points.push((value, Some(n / 100.0)));
            any = true;
            t.next();
        }
        if !any {
            points.push((value, None));
        }
        if !t.eat_punct(',') {
            break;
        }
    }
    if *t.peek() != Tok::Punct(')') || points.len() < 2 {
        return t.fail("`linear()` takes two points or more, as in `linear(0, 0.8 30%, 1)`");
    }
    let last = points.len() - 1;
    points[0].1.get_or_insert(0.0);
    points[last].1.get_or_insert(1.0);
    let mut done: Vec<LinearPoint> = Vec::new();
    for (i, (value, at)) in points.iter().enumerate() {
        let before = done.last().map_or(0.0, |p: &LinearPoint| p.at);
        let at = at.unwrap_or_else(|| {
            let ahead = (i..=last).find_map(|n| points[n].1.map(|at| (n, at)));
            let (n, next) = ahead.expect("the last one has a time");
            before + (next.max(before) - before) / (n - i + 1) as f32
        });
        done.push(LinearPoint { value: *value, at: if i == 0 { at } else { at.max(before) } });
    }
    Ok(Timing::Linear(done.into()))
}

impl Parse for Count {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("infinite") { Ok(Count::Infinite) } else { Ok(Count::Times(f32::parse(t)?.max(0.0))) }
    }
}

impl Parse for Transition {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let mut it = Transition::NONE;
        let mut found = 0;
        while !t.done() && *t.peek() != Tok::Punct(',') {
            match t.peek() {
                Tok::Dimension(..) => {
                    let seconds = time(t)?;
                    *if found == 0 { &mut it.seconds } else { &mut it.delay } = seconds;
                    found += 1;
                }
                _ => match t.attempt::<Timing>() {
                    Some(timing) => it.timing = timing,
                    None if matches!(t.peek(), Tok::Function(_)) => it.timing = Timing::parse(t)?,
                    None => it.what = Channel::parse(t)?,
                },
            }
        }
        if found == 0 { t.fail("a transition needs a duration, as in `opacity 120ms`") } else { Ok(it) }
    }
}
impl Parse for Items<Transition> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("none") { Ok(vec![].into()) } else { t.list().map(Into::into) }
    }
}

impl Parse for Animation {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let mut it = Animation::NONE;
        let mut found = 0;
        while !t.done() && *t.peek() != Tok::Punct(',') {
            if let Tok::Dimension(..) = t.peek() {
                let seconds = time(t)?;
                *if found == 0 { &mut it.seconds } else { &mut it.delay } = seconds;
                found += 1;
            } else if matches!(t.peek(), Tok::Function(_)) {
                it.timing = Timing::parse(t)?;
            } else if let Some(timing) = t.attempt() {
                it.timing = timing;
            } else if let Some(count) = t.attempt() {
                it.count = count;
            } else if let Some(direction) = t.attempt() {
                it.direction = direction;
            } else if let Some(fill) = t.attempt() {
                it.fill = fill;
            } else if let Some(state) = t.attempt() {
                it.state = state;
            } else {
                match t.next() {
                    Tok::Ident(name) if it.name.is_empty() => it.name = name.into(),
                    other => return t.fail_at(t.at - 1, format!("unexpected {other} in an animation")),
                }
            }
        }
        if it.name.is_empty() {
            return t.fail("an animation needs the name of its `@keyframes`, as in `spin 1s linear infinite`");
        }
        if found == 0 { t.fail("an animation needs a duration, as in `spin 1s`") } else { Ok(it) }
    }
}
impl Parse for Items<Animation> {
    fn parse(t: &mut Tokens) -> Result<Self> {
        if t.eat_word("none") { Ok(vec![].into()) } else { t.list().map(Into::into) }
    }
}

/// `top left`, `50% 0`, `center`
impl Parse for Origin {
    fn parse(t: &mut Tokens) -> Result<Self> {
        let mut it = Origin::CENTER;
        // A single length is x; what has a name knows its side.
        let mut sides = 0;
        while !t.done() {
            let part = |v: f32| Length::Percent(v);
            if t.eat_word("left") {
                it.x = part(0.0);
            } else if t.eat_word("right") {
                it.x = part(1.0);
            } else if t.eat_word("top") {
                it.y = part(0.0);
            } else if t.eat_word("bottom") {
                it.y = part(1.0);
            } else if !t.eat_word("center") {
                let length = Length::parse(t)?;
                *if sides == 0 { &mut it.x } else { &mut it.y } = length;
            }
            sides += 1;
        }
        if (1..=2).contains(&sides) {
            Ok(it)
        } else {
            t.fail("expected one or two of left, right, top, bottom, center or a length")
        }
    }
}
