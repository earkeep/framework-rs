//! Services: how long they live, who gets which, and what happens when something is wrong.

#![allow(clippy::new_without_default)]

use std::cell::{Cell, RefCell};

use earkeep_framework::{
    container::{Factory, Lazy, Store},
    lifecycle::Life,
    prelude::*,
};

thread_local!(static LOG: RefCell<Vec<&'static str>> = const { RefCell::new(vec![]) });
fn log(what: &'static str) {
    LOG.with_borrow_mut(|l| l.push(what));
}
fn logged() -> Vec<&'static str> {
    LOG.take()
}

pub struct Api;
#[service]
impl Api {
    pub fn new() -> Self {
        log("api made");
        Self
    }
    fn start(self: Rc<Self>, life: Life) {
        log("api started");
        life.on_end(|| log("api ended"));
    }
}

pub struct Model {
    api: Rc<Api>,
}
#[service]
impl Model {
    pub fn new(api: Rc<Api>) -> Self {
        Self { api }
    }
    fn start(self: Rc<Self>, life: Life) {
        life.on_end(|| log("model ended"));
    }
}

/// These two know each other, which only `Lazy` allows.
pub struct Chicken {
    egg: Lazy<Egg>,
}
#[service]
impl Chicken {
    pub fn new(egg: Lazy<Egg>) -> Self {
        Self { egg }
    }
}
pub struct Egg {
    chicken: Rc<Chicken>,
}
#[service]
impl Egg {
    pub fn new(chicken: Rc<Chicken>) -> Self {
        Self { chicken }
    }
}

#[derive(Props)]
pub struct ReportProps {
    pub name: String,
}
pub struct Report {
    props: Props<ReportProps>,
    api: Rc<Api>,
}
#[service]
impl Report {
    pub fn new(props: Props<ReportProps>, api: Rc<Api>) -> Self {
        Self { props, api }
    }
    fn start(self: Rc<Self>, life: Life) {
        life.on_end(|| log("report ended"));
    }
}
pub struct Reports {
    make: Factory<Report, ReportProps>,
}
#[service]
impl Reports {
    pub fn new(make: Factory<Report, ReportProps>) -> Self {
        Self { make }
    }
}

container! { pub App { provides: [Api, Model, Chicken, Egg] } }
container! { pub Page { needs: [Api], provides: [Report, Reports] } }

fn app() -> Rc<Store> {
    Store::root("root", |_| ()).open::<App>(Life::new())
}

#[test]
fn services_are_made_once_when_wanted_and_end_in_reverse() {
    let store = app();
    assert_eq!(logged(), [""; 0], "nothing is made before someone asks");
    let model = store.get::<Model>();
    assert!(Rc::ptr_eq(&model.api, &store.get::<Api>()));
    assert_eq!(logged(), ["api made", "api started"]);
    store.end();
    assert_eq!(logged(), ["model ended", "api ended"]);
}

#[test]
fn lazy_allows_a_circle() {
    let store = app();
    let egg = store.get::<Egg>();
    assert!(Rc::ptr_eq(&egg.chicken.egg.get(), &egg));
}

#[test]
fn a_page_shares_what_is_above_and_a_factory_makes_many() {
    let app = app();
    let page = app.open::<Page>(Life::new());
    let reports = page.get::<Reports>();
    let first = reports.make.create(ReportProps { name: "A".into() });
    let second = reports.make.create(ReportProps { name: "B".into() });
    assert_eq!((first.props.name(), second.props.name()), ("A".into(), "B".into()));
    assert!(Rc::ptr_eq(&first.api, &app.get::<Api>()));
    logged();
    drop(first);
    assert_eq!(logged(), ["report ended"], "a report ends with its owner");
}

#[test]
#[should_panic(expected = "is not provided to `root` or anything above it")]
fn a_store_says_what_is_missing() {
    Store::root("root", |_| ()).get::<Api>();
}

pub struct Left {
    _right: Rc<Right>,
}
#[service]
impl Left {
    pub fn new(right: Rc<Right>) -> Self {
        Self { _right: right }
    }
}
pub struct Right {
    _left: Rc<Left>,
}
#[service]
impl Right {
    pub fn new(left: Rc<Left>) -> Self {
        Self { _left: left }
    }
}
container! { pub Circle { provides: [Left, Right] } }

#[test]
#[should_panic(expected = "in a circle")]
fn a_circle_is_named() {
    Store::root("root", |_| ()).open::<Circle>(Life::new()).get::<Left>();
}

#[test]
fn effects_of_a_service_end_with_it() {
    let life = Life::new();
    let (value, seen) = (Value::new(1), Rc::new(Cell::new(0)));
    life.effect({
        let (value, seen) = (value.clone(), seen.clone());
        move || seen.set(value.get())
    });
    value.set(2);
    earkeep_framework::reactive::flush();
    assert_eq!(seen.get(), 2);
    life.end();
    value.set(3);
    earkeep_framework::reactive::flush();
    assert_eq!(seen.get(), 2);
}
