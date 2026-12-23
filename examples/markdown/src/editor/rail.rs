//! Where the cards in the margin go: each beside its words, or as near as the others let it.

pub const GAP: f32 = 8.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Where its words are.
    pub wanted: f32,
    pub height: f32,
    pub name: String,
    /// A comment being written.
    pub is_new: bool,
    /// It has the keyboard's focus.
    pub focused: bool,
    /// The caret is in its words.
    pub lit: bool,
}

/// Moves a card into view, if it fits there at all. `view` is the part of the window that shows
/// the margin, and `top` where the margin starts, both in the window.
pub fn fitted(wanted: f32, height: f32, view: Option<(f32, f32)>, top: f32) -> f32 {
    const EDGE: f32 = 16.0;
    let Some((from, to)) = view else { return wanted };
    let (lowest, highest) = ((to - top - height - EDGE).floor(), from - top + EDGE);
    if lowest <= highest { wanted } else { wanted.max(highest).min(lowest) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Arranged {
    pub tops: Vec<f32>,
    /// The card that was read last. It stays beside its words when the caret has left them.
    pub reading: Option<String>,
    pub bottom: f32,
}

/// One card is where it wants to be; those after it are pushed down, and those before it up.
pub fn arrange(cards: &[Card], reading: Option<String>, fit: impl Fn(&Card) -> f32) -> Arranged {
    let mut order: Vec<usize> = (0..cards.len()).collect();
    order.sort_by(|a, b| cards[*a].wanted.total_cmp(&cards[*b].wanted));
    let find = |is: &dyn Fn(&Card) -> bool| order.iter().position(|i| is(&cards[*i]));
    let mut active = find(&|c| c.focused).or_else(|| find(&|c| c.is_new)).or_else(|| find(&|c| c.lit));
    let mut reading = reading;
    match active {
        Some(i) if !cards[order[i]].is_new => reading = Some(cards[order[i]].name.clone()),
        Some(_) => {}
        None => active = reading.as_ref().and_then(|name| find(&|c| c.name == *name)),
    }

    let mut tops = vec![0.0; cards.len()];
    let first = active.unwrap_or(0);
    let mut free = f32::NEG_INFINITY;
    for (i, &card) in order.iter().enumerate().skip(first) {
        let own = active == Some(i);
        tops[card] = if own { fit(&cards[card]) } else { cards[card].wanted.max(free) };
        free = tops[card] + cards[card].height + GAP;
    }
    for i in (0..first).rev() {
        let below = tops[order[i + 1]];
        tops[order[i]] = cards[order[i]].wanted.min(below - cards[order[i]].height - GAP);
    }
    let bottom = cards.iter().zip(&tops).map(|(c, top)| top + c.height).fold(0.0, f32::max);
    Arranged { tops, reading, bottom }
}
