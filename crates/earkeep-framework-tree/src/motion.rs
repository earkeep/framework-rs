//! What is under way: transitions, animations, and elements that leave.

use std::{
    collections::HashMap,
    rc::{Rc, Weak},
    time::Duration,
};

use earkeep_framework_lifecycle::{Done, clock};
use earkeep_framework_style::{
    Animation, Channel, Count, Decl, Direction, Fill, Items, Keyframe, PlayState, Style, Timing, Transition,
};

use crate::{
    Event, EventKind, Next, NodeId, Tag, Tree,
    animate::Look,
    event::dispatch,
    node::Node,
    pose::{Flow, Pose},
    tree::{Inner, Shared},
};

/// Without what a small number loses: 0.1 is 100 milliseconds and not a hair more.
fn exact(seconds: f32) -> f64 {
    (seconds as f64 * 1e6).round() / 1e6
}

/// One channel on its way to what the styles say.
#[derive(Clone, Debug)]
struct Change {
    channel: Channel,
    from: Rc<Pose>,
    start: f64,
    seconds: f32,
    delay: f32,
    timing: Timing,
    /// How much of the whole way this is, for one that turned round before its end.
    part: f32,
    /// The width or height at the start and at the end, where the styles do not say it in pixels.
    /// The one at the end is found by laying the page out.
    sides: (Option<f32>, Option<f32>),
}
impl Change {
    fn end(&self) -> f64 {
        self.start + exact(self.delay) + exact(self.seconds)
    }
    fn progress(&self, now: f64) -> f32 {
        let passed = (now - self.start) as f32 - self.delay;
        if passed <= 0.0 {
            0.0
        } else if passed >= self.seconds {
            1.0
        } else {
            self.timing.at(passed / self.seconds)
        }
    }
    fn apply(&self, pose: &mut Pose, to: &Pose, now: f64) {
        let t = self.progress(now);
        if let (Channel::Width | Channel::Height, (Some(a), Some(b))) = (self.channel, self.sides) {
            pose.flow.set_side(self.channel, a + (b - a) * t);
        } else {
            pose.mix(&self.from, to, self.channel, t);
        }
    }
}

/// `50% { … }`, worked out for one element.
#[derive(Clone, Debug)]
pub(crate) struct Stop {
    at: f32,
    timing: Option<Timing>,
    channels: Vec<Channel>,
    pose: Pose,
}

/// Who started an animation from code. When the last trace of it is gone, whoever waits is told.
#[derive(Debug)]
pub(crate) struct Owner {
    pub id: u64,
    pub style: Style,
    pub done: DoneOnDrop,
}
pub(crate) struct DoneOnDrop(pub Done);
impl std::fmt::Debug for DoneOnDrop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Done")
    }
}
impl Drop for DoneOnDrop {
    fn drop(&mut self) {
        self.0.end(false);
    }
}

/// One `animation` of an element.
#[derive(Clone, Debug)]
pub(crate) struct Play {
    spec: Animation,
    owner: Option<Rc<Owner>>,
    start: f64,
    /// How long it had run when it was paused.
    held: Option<f64>,
    /// Paused by code and not by its style.
    held_by_code: bool,
    stops: Vec<Stop>,
    channels: Vec<Channel>,
    ended: bool,
}

impl Play {
    /// Without the delay; `None` if it never ends.
    fn length(&self) -> Option<f64> {
        match self.spec.count {
            Count::Infinite if self.spec.seconds > 0.0 => None,
            Count::Infinite => Some(0.0),
            Count::Times(n) => Some(exact(self.spec.seconds * n)),
        }
    }
    fn passed(&self, now: f64) -> f64 {
        self.held.unwrap_or(now - self.start) - exact(self.spec.delay)
    }
    fn end(&self) -> Option<f64> {
        if self.held.is_some() {
            return None;
        }
        self.length().map(|length| self.start + exact(self.spec.delay) + length)
    }
    fn has_ended(&self, now: f64) -> bool {
        // Less than a frame can show, against rounding.
        self.length().is_some_and(|length| self.passed(now) >= length - 1e-6)
    }

    /// Where between its first and its last keyframe it is, if it shows at all.
    fn position(&self, now: f64) -> Option<f32> {
        let passed = self.passed(now);
        let fills = |a: Fill| self.spec.fill == a || self.spec.fill == Fill::Both;
        let at_end = |n: f32| {
            let round = (n.ceil() - 1.0).max(0.0);
            (round as i64, n - round)
        };
        let (round, part) = if passed < 0.0 {
            if !fills(Fill::Backwards) {
                return None;
            }
            (0, 0.0)
        } else if self.has_ended(now) {
            if !fills(Fill::Forwards) {
                return None;
            }
            match self.spec.count {
                Count::Times(n) => at_end(n),
                Count::Infinite => (0, 1.0),
            }
        } else {
            let all = passed / exact(self.spec.seconds).max(1e-6);
            (all as i64, all.fract() as f32)
        };
        let odd = round % 2 == 1;
        let backwards = match self.spec.direction {
            Direction::Normal => false,
            Direction::Reverse => true,
            Direction::Alternate => odd,
            Direction::AlternateReverse => !odd,
        };
        Some(if backwards { 1.0 - part } else { part })
    }

    fn apply(&self, pose: &mut Pose, base: &Pose, now: f64) {
        let Some(at) = self.position(now) else { return };
        for &channel in &self.channels {
            let of = |s: &&Stop| s.channels.contains(&channel);
            let before = self.stops.iter().filter(of).rfind(|s| s.at <= at);
            let after = self.stops.iter().filter(of).find(|s| s.at > at);
            // What has no first or last keyframe starts from or goes to what the styles say.
            let (from, start) = before.map_or((base, 0.0), |s| (&s.pose, s.at));
            let (to, end) = after.map_or((if start >= 1.0 { from } else { base }, 1.0), |s| (&s.pose, s.at));
            let timing = before.and_then(|s| s.timing.as_ref()).unwrap_or(&self.spec.timing);
            let t = if end > start { timing.at((at - start) / (end - start)) } else { 1.0 };
            pose.mix(from, to, channel, t);
        }
    }
}

/// What only elements have that move or have moved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Motion {
    changes: Vec<Change>,
    plays: Vec<Play>,
    /// What the styles say. The node has what is on screen.
    flow: Flow,
    /// How it looks at the time of the last tick.
    shown: Look,
}

impl Node {
    /// How the element looks in this frame.
    pub fn shown(&self) -> &Look {
        self.motion.as_ref().map_or(&self.look, |m| &m.shown)
    }
    /// Where it is going to be.
    fn target(&self) -> Pose {
        let flow = match &self.motion {
            Some(motion) => motion.flow.clone(),
            None => Flow { taffy: self.taffy.clone(), font: self.font },
        };
        Pose { look: self.look.clone(), flow }
    }
    /// Without the animations: a transition does not start from those.
    fn on_the_way(&self, now: f64) -> Pose {
        let to = self.target();
        let mut pose = to.clone();
        for change in self.motion.iter().flat_map(|m| &m.changes) {
            change.apply(&mut pose, &to, now);
        }
        pose
    }
    /// When it looks different from now by itself.
    pub fn next(&self, now: f64) -> Next {
        let Some(motion) = &self.motion else { return Next::Idle };
        let starts = motion.changes.iter().map(|c| c.start + exact(c.delay));
        let plays = motion.plays.iter().filter(|p| !p.ended && p.held.is_none());
        let first = starts.chain(plays.map(|p| p.start + exact(p.spec.delay))).min_by(f64::total_cmp);
        match first {
            None => Next::Idle,
            Some(at) if at > now => Next::At(Duration::from_secs_f64(at)),
            Some(_) => Next::Now,
        }
    }
    /// When all that is under way and has an end is over.
    fn settles(&self, now: f64) -> f64 {
        let Some(motion) = &self.motion else { return now };
        let changes = motion.changes.iter().map(Change::end);
        changes.chain(motion.plays.iter().filter_map(Play::end)).fold(now, f64::max)
    }
}

/// What a restyle found out.
pub(crate) struct Styled {
    pub pose: Pose,
    /// What an element that just appeared starts from.
    pub starting: Option<Pose>,
    pub transitions: Items<Transition>,
    pub plays: Vec<(Animation, Vec<Stop>, Option<Rc<Owner>>)>,
    pub first: bool,
    /// Transitions are over at once.
    pub at_once: bool,
    /// So are animations, if they have an end.
    pub reduced: bool,
}

impl Inner {
    /// Takes over new styles: what may change bit by bit starts to. Returns whether the layout has
    /// to be worked out again, and whether the text has to be shaped again.
    pub fn go_to(&mut self, id: NodeId, styled: Styled, now: f64) -> (bool, bool) {
        let Styled { pose: to, starting, transitions, plays, first, at_once, reduced } = styled;
        let node = &mut self.nodes[id];
        let transitions = if at_once { Items::Fixed(&[]) } else { transitions };
        if node.motion.is_none() && transitions.is_empty() && plays.is_empty() {
            let changed = (first || node.taffy != to.flow.taffy, node.font != to.flow.font);
            (node.look, node.taffy, node.font) = (to.look, to.flow.taffy, to.flow.font);
            return changed;
        }

        let old = starting.unwrap_or_else(|| if first { to.clone() } else { node.target() });
        let current = if first { old.clone() } else { node.on_the_way(now) };
        let mut motion = node.motion.take().map_or_else(Motion::default, |m| *m);
        let mut running = std::mem::take(&mut motion.changes);
        let from = Rc::new(current);
        for &channel in Channel::PAINT.iter().chain(Channel::LAYOUT) {
            let last = running.iter().position(|c| c.channel == channel).map(|i| running.swap_remove(i));
            let Some(how) = transitions.iter().rev().find(|t| t.what.covers(channel)) else { continue };
            if old.is_same(&to, channel) {
                // Restyled on the way: keep going.
                motion.changes.extend(last);
                continue;
            }
            if how.seconds + how.delay <= 0.0 || from.is_same(&to, channel) {
                continue;
            }
            let is_side = matches!(channel, Channel::Width | Channel::Height);
            let mut sides = (None, None);
            if !Pose::default().mix(&from, &to, channel, 0.5) {
                if !is_side {
                    continue;
                }
                let size = node.layout.size;
                let laid_out = if channel == Channel::Width { size.width } else { size.height };
                sides.0 = from.flow.side(channel).or((!first).then_some(laid_out));
                sides.1 = to.flow.side(channel);
                if sides.0.is_none() {
                    continue;
                }
                if sides.1.is_none() {
                    self.unmeasured.push(id);
                }
            }
            let mut change = Change {
                channel,
                from: from.clone(),
                start: now,
                seconds: how.seconds,
                delay: how.delay,
                timing: how.timing.clone(),
                part: 1.0,
                sides,
            };
            // Back to where it came from: the way is shorter, and takes less time.
            if let Some(last) = last.filter(|c| c.from.is_same(&to, channel)) {
                change.part = (last.progress(now) * last.part + 1.0 - last.part).abs().min(1.0);
                change.seconds *= change.part;
                if change.delay < 0.0 {
                    change.delay *= change.part;
                }
            }
            motion.changes.push(change);
        }

        let mut before = std::mem::take(&mut motion.plays);
        for (mut spec, stops, owner) in plays {
            let same = |p: &Play| match (&p.owner, &owner) {
                (Some(a), Some(b)) => a.id == b.id && p.spec.name == spec.name,
                (None, None) => p.spec.name == spec.name,
                _ => false,
            };
            let old = before.iter().position(same).map(|i| before.remove(i));
            if reduced && spec.count != Count::Infinite {
                (spec.seconds, spec.delay) = (0.0, 0.0);
            }
            let mut channels: Vec<Channel> = stops.iter().flat_map(|s| s.channels.iter().copied()).collect();
            channels.sort_unstable();
            channels.dedup();
            let paused = spec.state == PlayState::Paused;
            let mut play = match old {
                Some(old) => Play { spec, stops, channels, ..old },
                None => {
                    Play { spec, owner, start: now, held: None, held_by_code: false, stops, channels, ended: false }
                }
            };
            play.hold(paused || play.held_by_code, now);
            motion.plays.push(play);
        }

        (motion.flow, node.look) = (to.flow, to.look);
        if first {
            (node.taffy, node.font) = (motion.flow.taffy.clone(), motion.flow.font);
        }
        // A tick follows before anything is drawn. It also finds out what moved.
        motion.shown = node.look.clone();
        node.motion = Some(Box::new(motion));
        self.moving.insert(id);
        (first, first)
    }

    /// Lays the page out as it will be, for sizes that only the layout knows.
    pub fn measure_ends(&mut self) {
        let ids = std::mem::take(&mut self.unmeasured);
        let ids: Vec<_> = ids.into_iter().filter(|id| self.nodes.contains_key(*id)).collect();
        if ids.is_empty() {
            return;
        }
        for &id in &ids {
            let node = &mut self.nodes[id];
            if let Some(motion) = &node.motion {
                node.taffy = motion.flow.taffy.clone();
            }
            self.dirty_layout(id);
        }
        self.run_layout();
        for id in ids {
            let size = self.nodes[id].layout.size;
            for change in self.nodes[id].motion.iter_mut().flat_map(|m| &mut m.changes) {
                let side = if change.channel == Channel::Width { size.width } else { size.height };
                if change.sides.0.is_some() {
                    change.sides.1.get_or_insert(side);
                }
            }
        }
    }

    /// Brings all that moves to where it is at this time.
    pub fn tick(&mut self, now: f64) {
        for id in self.moving.iter().copied().collect::<Vec<_>>() {
            let Some(node) = self.nodes.get(id).filter(|n| n.motion.is_some()) else {
                self.moving.remove(&id);
                continue;
            };
            let to = node.target();
            let mut pose = to.clone();
            let mut motion = self.nodes[id].motion.take().expect("only those are here");
            let changes = motion.changes.len();
            motion.changes.retain(|c| c.end() > now + 1e-6);
            if changes > motion.changes.len() {
                self.ended.push((id, EventKind::TransitionEnd, "".into()));
            }
            motion.changes.iter().for_each(|c| c.apply(&mut pose, &to, now));
            for play in &mut motion.plays {
                play.apply(&mut pose, &to, now);
                if !play.ended && play.has_ended(now) {
                    play.ended = true;
                    self.ended.push((id, EventKind::AnimationEnd, play.spec.name.clone()));
                }
            }
            // What code started is over when all of its animations are.
            let over: Vec<_> = motion
                .plays
                .iter()
                .filter_map(|p| p.owner.clone())
                .filter(|o| motion.plays.iter().all(|p| p.ended || p.owner.as_ref().is_none_or(|p| p.id != o.id)))
                .collect();
            over.iter().for_each(|o| o.done.0.end(true));
            motion.plays.retain(|p| {
                let holds = matches!(p.spec.fill, Fill::Forwards | Fill::Both);
                p.owner.as_ref().is_none_or(|o| holds || !over.iter().any(|done| done.id == o.id))
            });

            let node = &mut self.nodes[id];
            node.played.retain(|o| motion.plays.iter().any(|p| p.owner.as_ref().is_some_and(|p| p.id == o.id)));
            let (moved, reshaped) = (node.taffy != pose.flow.taffy, node.font != pose.flow.font);
            (node.taffy, node.font) = (pose.flow.taffy, pose.flow.font);
            motion.shown = pose.look;
            let rests = motion.changes.is_empty() && motion.plays.iter().all(|p| p.ended || p.held.is_some());
            if rests {
                self.moving.remove(&id);
            }
            // One that has ended is remembered, or the next restyle would start it again.
            node.motion = (!rests || !motion.plays.is_empty()).then_some(motion);
            if reshaped {
                self.reshape(id);
                let spans = self.nodes[id].children.clone();
                self.restyle.extend(spans.into_iter().filter(|c| self.nodes[*c].tag == Tag::Span));
            }
            if moved {
                self.dirty_layout(id);
            }
        }
    }

    /// When something that moves changes the picture next.
    pub fn next_move(&self, now: f64) -> Next {
        let nodes = self.moving.iter().filter_map(|id| self.nodes.get(*id)).filter(|n| n.placed.visible);
        nodes.map(|n| n.next(now)).fold(Next::Idle, Next::sooner)
    }

    /// The keyframes of an element, by name. Of two with one name the later counts.
    pub fn keyframes(styles: &[Items<Decl>]) -> HashMap<&str, &Items<Keyframe>> {
        let all = styles.iter().flat_map(|decls| decls.iter());
        all.filter_map(|d| if let Decl::Keyframes(name, frames) = d { Some((&**name, frames)) } else { None }).collect()
    }
    pub fn stop(frame: &Keyframe, pose: Pose) -> Stop {
        let mut channels: Vec<_> = frame.decls.iter().filter_map(Decl::channel).collect();
        channels.sort_unstable();
        channels.dedup();
        Stop { at: frame.at, timing: frame.timing.clone(), channels, pose }
    }

    fn inside(&self, id: NodeId) -> Vec<NodeId> {
        let (mut all, mut at) = (vec![id], 0);
        while let Some(id) = all.get(at) {
            all.extend(self.nodes[*id].children.iter().copied());
            at += 1;
        }
        all
    }

    /// Whose `@leaving` counts when this is taken away: its own, and in a layer also the outermost
    /// ones inside, since the panel in it is what is seen. Not the rows in the panel.
    fn leavers(&self, id: NodeId) -> Vec<NodeId> {
        let node = &self.nodes[id];
        let mut found: Vec<_> = node.leaves.then_some(id).into_iter().collect();
        let mut stack = if node.tag == Tag::Layer { node.children.clone() } else { vec![] };
        while let Some(id) = stack.pop() {
            let node = &self.nodes[id];
            if node.leaves {
                found.push(id);
            } else if node.tag != Tag::Layer {
                stack.extend(&node.children);
            }
        }
        found
    }

    /// Starts what `@leaving` says, if the element says anything. Returns when it is over.
    fn leave(&mut self, id: NodeId, now: f64) -> Option<f64> {
        let node = &self.nodes[id];
        if !node.styled || !node.placed.visible || node.is_inline() || self.reduced_motion {
            return None;
        }
        let leavers = self.leavers(id);
        if leavers.is_empty() {
            return None;
        }
        for id in self.inside(id) {
            let node = &mut self.nodes[id];
            node.gone = true;
            node.handlers.clear();
            (node.attrs.on_edit, node.attrs.on_check) = (None, None);
        }
        let mut end = now;
        for id in leavers {
            self.nodes[id].is_leaving = true;
            self.restyle(id, now);
            end = end.max(self.nodes[id].settles(now));
        }
        (end > now).then_some(end)
    }

    /// As [`Inner::leave`], with the layers inside. Those that do not leave go to `bare`.
    fn leave_with_layers(&mut self, id: NodeId, now: f64, bare: &mut Vec<NodeId>) -> Option<f64> {
        let mut end = self.leave(id, now)?;
        for layer in self.layers_in(id) {
            match self.leave(layer, now) {
                Some(its) => end = end.max(its),
                None => bare.push(layer),
            }
        }
        Some(end)
    }
    /// The outer ones first.
    fn layers_in(&self, id: NodeId) -> Vec<NodeId> {
        self.inside(id).into_iter().skip(1).filter(|l| self.nodes[*l].tag == Tag::Layer).collect()
    }
}

impl Tree {
    /// Keeps an element that was taken away on screen, if it wants to leave bit by bit. A layer
    /// in one that does not is kept too, by itself.
    pub(crate) fn keep_leaving(&self, id: NodeId) -> bool {
        let now = clock::now();
        let (mut kept, mut bare) = (vec![], vec![]);
        {
            let s = &mut *self.0.state.borrow_mut();
            let seconds = now.as_secs_f64();
            // Where things are now, and not in the last frame.
            s.tick(seconds);
            if let Some(end) = s.leave_with_layers(id, seconds, &mut bare) {
                kept.push((id, end));
            } else {
                for layer in s.layers_in(id) {
                    // One in another that is kept stays there.
                    if s.nodes[layer].gone {
                        continue;
                    }
                    let Some(end) = s.leave_with_layers(layer, seconds, &mut bare) else { continue };
                    let root = s.root;
                    if let Some(parent) = s.nodes[layer].parent.replace(root) {
                        s.nodes[parent].children.retain(|c| *c != layer);
                    }
                    s.nodes[root].children.push(layer);
                    kept.push((layer, end));
                }
            }
        }
        bare.into_iter().for_each(|layer| self.erase(layer));
        for &(id, end) in &kept {
            let tree = Rc::downgrade(&self.0);
            let left = Duration::from_secs_f64(end).saturating_sub(now);
            clock::after(left, move || {
                if let Some(tree) = tree.upgrade().map(Tree) {
                    tree.erase(id);
                }
            });
        }
        kept.iter().any(|(kept, _)| *kept == id)
    }

    /// Takes away at once what is still leaving, as when the page closes.
    pub fn erase_leaving(&self) {
        let gone: Vec<_> = self.read(|s| s.nodes.iter().filter(|(_, n)| n.gone).map(|(id, _)| id).collect());
        gone.into_iter().for_each(|id| self.erase(id));
    }

    pub(crate) fn tell_ended(&self) {
        let ended = std::mem::take(&mut self.0.state.borrow_mut().ended);
        for (id, kind, name) in ended.into_iter().filter(|(id, ..)| self.exists(*id)) {
            let mut event = Event::new(self, kind, id);
            event.value = Some(name.to_string());
            dispatch(self, &event);
        }
    }

    /// Runs the `animation` of a style on an element, on top of what its own styles do.
    pub fn play(&self, id: NodeId, style: &Style) -> Playing {
        let done = Done::new();
        let play = self.0.next_play.replace(self.0.next_play.get() + 1);
        if self.exists(id) {
            self.edit(|s| {
                let owner = Owner { id: play, style: style.clone(), done: DoneOnDrop(done.clone()) };
                s.nodes[id].played.push(Rc::new(owner));
                s.restyle.insert(id);
            });
        } else {
            done.end(false);
        }
        Playing { tree: Rc::downgrade(&self.0), node: id, id: play, done }
    }
}

impl Play {
    fn hold(&mut self, on: bool, now: f64) {
        match (on, self.held) {
            (true, None) => self.held = Some(now - self.start),
            (false, Some(held)) => (self.start, self.held) = (now - held, None),
            _ => {}
        }
    }
}

/// An animation that code started. It goes on when this is dropped. Waiting for it says whether it
/// came to its end: `row.play(&SHAKE).await`.
#[derive(Clone)]
pub struct Playing {
    tree: Weak<Shared>,
    node: NodeId,
    id: u64,
    done: Done,
}

impl Playing {
    pub(crate) fn none() -> Self {
        let done = Done::new();
        done.end(false);
        Self { tree: Weak::new(), node: NodeId::default(), id: 0, done }
    }
    pub fn has_ended(&self) -> bool {
        self.done.has_ended()
    }

    fn each(&self, f: impl Fn(&mut Play, f64)) {
        let Some(tree) = self.tree.upgrade().map(Tree).filter(|t| t.exists(self.node)) else { return };
        let now = clock::now().as_secs_f64();
        tree.edit(|s| {
            // It may have been started just now.
            s.restyle_dirty(now);
            if let Some(motion) = &mut s.nodes[self.node].motion {
                motion
                    .plays
                    .iter_mut()
                    .filter(|p| p.owner.as_ref().is_some_and(|o| o.id == self.id))
                    .for_each(|p| f(p, now));
                s.moving.insert(self.node);
            }
        });
    }
    pub fn pause(&self) {
        self.each(|play, now| {
            play.held_by_code = true;
            play.hold(true, now);
        });
    }
    pub fn resume(&self) {
        self.each(|play, now| {
            play.held_by_code = false;
            play.hold(play.spec.state == PlayState::Paused, now);
        });
    }
    /// Goes to a time since its start, delay included.
    pub fn seek(&self, to: Duration) {
        self.each(|play, now| {
            play.ended = false;
            match &mut play.held {
                Some(held) => *held = to.as_secs_f64(),
                None => play.start = now - to.as_secs_f64(),
            }
        });
    }
    /// Goes to its end. One without an end stops.
    pub fn finish(&self) {
        self.each(|play, now| {
            (play.held, play.held_by_code) = (None, false);
            match play.length() {
                Some(length) => play.start = now - exact(play.spec.delay) - length - 1.0,
                None => (play.spec.count, play.start) = (Count::Times(0.0), now - exact(play.spec.delay) - 1.0),
            }
        });
    }
    /// Takes it off the element, also if it held its last keyframe.
    pub fn stop(&self) {
        self.done.end(false);
        let Some(tree) = self.tree.upgrade().map(Tree).filter(|t| t.exists(self.node)) else { return };
        tree.edit(|s| {
            s.nodes[self.node].played.retain(|o| o.id != self.id);
            s.restyle.insert(self.node);
        });
    }
}

impl std::future::Future for Playing {
    type Output = bool;
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<bool> {
        std::pin::Pin::new(&mut self.done).poll(cx)
    }
}
