//! What a click on a link does. After `links.browser.test.ts`.

mod desk;

use desk::{Desk, open};
use earkeep_framework::tree::Modifiers;
use markdown::editor::Mode;

const NOTE: &str = "See [the budget](Budget.md) and [the site](https://earkeep.com) today.\n";

fn click(d: &Desk, phrase: &str, keys: Modifiers) {
    let p = d.point_of(phrase, 5);
    d.click_at(p.x, p.y, keys);
}
fn opened(d: &Desk) -> Vec<String> {
    d.files.opened.borrow().clone()
}

#[test]
fn opens_while_reading() {
    let d = open(NOTE, Mode::View);
    click(&d, "the budget", Modifiers::NONE);
    click(&d, "the site", Modifiers::NONE);
    assert_eq!(opened(&d), ["Budget.md", "https://earkeep.com"]);
}
#[test]
fn takes_the_caret_while_writing_and_opens_with_a_key_held() {
    for mode in [Mode::Edit, Mode::Suggest] {
        let d = open(NOTE, mode);
        click(&d, "the budget", Modifiers::NONE);
        assert!(opened(&d).is_empty());
        assert_eq!(d.caret(), Some((0, "See the b".to_owned())));
        click(&d, "the budget", Modifiers::CMD);
        click(&d, "the site", Modifiers::SHIFT);
        assert_eq!(opened(&d), ["Budget.md", "https://earkeep.com"]);
    }
}

/// After `remote_image.test.ts`.
#[test]
fn a_picture_from_elsewhere_is_never_asked_for() {
    let remote = [
        "https://attacker.test/?d=secret",
        "HTTPS://attacker.test/a.png",
        "//attacker.test/a.png",
        "ftp://attacker.test/a.png",
        "http:attacker.test/a.png",
        "tauri://localhost/a.png",
        "&#47;&#47;attacker.test/a.png",
        "https&colon;//attacker.test/a.png",
        "\\\\\\\\attacker.test/a.png",
        "%5C%5Cattacker.test/a.png",
    ];
    for url in remote {
        let d = open(&format!("Look ![the plan]({url}) now.\n\n![the plan]({url})\n"), Mode::View);
        assert_eq!(d.files.asked.borrow().as_slice(), [] as [String; 0], "{url}");
        assert!(d.ui.has_text("Picture: the plan"));
    }
    let d = open("![a](img/a.png)\n", Mode::View);
    assert_eq!(*d.files.asked.borrow(), ["img/a.png"]);
}
#[test]
fn a_picture_from_elsewhere_is_a_link() {
    let d = open("Look ![the plan](//attacker.test/a.png) now.\n\n![big](https://attacker.test/b.png)\n", Mode::View);
    click(&d, "the plan", Modifiers::NONE);
    d.ui.by_text("Picture: big").click();
    assert_eq!(opened(&d), ["https://attacker.test/a.png", "https://attacker.test/b.png"]);

    let d = open("See [![badge](https://attacker.test/b.svg) it](https://example.com) now.\n", Mode::View);
    click(&d, "badge", Modifiers::NONE);
    assert_eq!(opened(&d), ["https://example.com"], "not a link within a link");
}
