use std::{cell::RefCell, collections::HashMap, rc::Rc};

use earkeep_framework::{
    reactive::Value,
    scene::{Point, Rect},
    tree::ElementRef,
};

use crate::{editor::Geometry, md::Id};

/// Where the lines are on screen, by the elements that show them.
#[derive(Clone, Default)]
pub struct Places(Rc<Inside>);

#[derive(Default)]
struct Inside {
    lines: RefCell<HashMap<Id, ElementRef>>,
    paper: ElementRef,
    desk: ElementRef,
    laid_out: Value<u32>,
}

impl PartialEq for Places {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Places {
    /// Called when a line is drawn. A line of a document that is gone can only be in here under a
    /// number that no line has now, or has been written over.
    pub fn put(&self, line: Id, element: ElementRef) {
        self.0.lines.borrow_mut().insert(line, element);
    }
    /// What the lines are on.
    pub fn paper(&self) -> &ElementRef {
        &self.0.paper
    }
    /// What scrolls, with the paper and the margin on it.
    pub fn desk(&self) -> &ElementRef {
        &self.0.desk
    }
    /// Has what asks for [`Places::laid_out`] look again at where things are.
    pub fn moved(&self) {
        self.0.laid_out.update(|n| *n += 1);
    }
    /// Reading it is enough.
    pub fn laid_out(&self) {
        self.0.laid_out.get();
    }
    fn get(&self, line: Id) -> Option<ElementRef> {
        self.0.lines.borrow().get(&line).cloned()
    }
    /// The line that a point is in or nearest to, of the given ones.
    pub fn line_at(&self, lines: &[Id], p: Point) -> Option<Id> {
        let away = |from: f32, to: f32, at: f32| (from - at).max(at - to).max(0.0);
        let distance = |line: &Id| {
            let r = self.bounds(*line)?;
            // First by height: beside a line is still in it.
            Some((away(r.y, r.bottom(), p.y), away(r.x, r.right(), p.x)))
        };
        let all = lines.iter().filter_map(|l| Some((*l, distance(l)?)));
        all.min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1))).map(|(line, _)| line)
    }
}
impl Geometry for Places {
    fn caret(&self, line: Id, offset: usize) -> Option<Rect> {
        self.get(line)?.caret_rect(offset)
    }
    fn offset_at(&self, line: Id, p: Point) -> Option<usize> {
        self.get(line)?.offset_at(p)
    }
    fn bounds(&self, line: Id) -> Option<Rect> {
        self.get(line)?.bounds()
    }
}
