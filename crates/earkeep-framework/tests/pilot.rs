//! What an agent does with an app, without the line to it.

use earkeep_framework::{
    prelude::*,
    shell::pilot::{act, difference, outline},
    testing::mount_plain,
};

#[derive(Default)]
struct Page {
    name: Value<String>,
    count: Value<u32>,
    is_covered: Value<bool>,
}
#[component]
impl View for Page {
    fn render(self: Rc<Self>) -> Template {
        view! {
            <input label="Name" bind={self.name} />
            <button on:click={|_| self.count.update(|n| *n += 1)}>"Add"</button>
            <button disabled>"Never"</button>
            <text role="status">{self.count.get()} " so far"</text>
            <box style={TALL} />
            <button on:click={|_| self.is_covered.set(true)}>"Cover"</button>
            {self.is_covered.get().then(|| view! { <layer modal label="Sure?" style={OVER}><button>"Yes"</button></layer> })}
        }
    }
}
const TALL: Style = css! { height: 300px; };
const OVER: Style = css! { position: absolute; inset: 0; padding: 400px 0 0; };

fn reference(ui: &Ui, line: &str) -> String {
    let page = outline(ui.tree(), false, false);
    let line = page.lines().find(|l| l.contains(line)).unwrap_or_else(|| panic!("no {line} in\n{page}"));
    line.split_once('[').unwrap().1.split_once(']').unwrap().0.to_owned()
}
fn go(ui: &Ui, body: &str) -> Result<String, String> {
    let before = outline(ui.tree(), false, false);
    act(ui.tree(), &serde_json::from_str(body).unwrap(), &mut || ui.settle())?;
    ui.settle();
    Ok(difference(&before, &outline(ui.tree(), false, false)))
}

#[test]
fn clicks_by_ref_and_says_what_changed() {
    let ui = mount_plain::<Page>(());
    let add = reference(&ui, "\"Add\"");
    let said = go(&ui, &format!(r#"{{"do":"click","ref":"{add}"}}"#)).unwrap();
    assert!(said.contains("gone - status \"0 so far\"") && said.contains("new  - status \"1 so far\""), "{said}");
    assert!(!said.contains("Never"), "only what changed: {said}");
}

#[test]
fn fills_types_and_presses() {
    let ui = mount_plain::<Page>(());
    let name = reference(&ui, "textbox");
    go(&ui, &format!(r#"{{"do":"fill","ref":"{name}","text":"Ada"}}"#)).unwrap();
    go(&ui, r#"{"do":"type","text":" B"}"#).unwrap();
    assert!(outline(ui.tree(), false, false).contains("= \"Ada B\" (focused)"));
    go(&ui, r#"{"do":"press","keys":"Backspace Backspace"}"#).unwrap();
    assert!(outline(ui.tree(), false, false).contains("= \"Ada\" (focused)"));
    let add = reference(&ui, "\"Add\"");
    assert!(go(&ui, &format!(r#"{{"do":"fill","ref":"{add}","text":"x"}}"#)).unwrap_err().contains("not a text field"));
    assert!(go(&ui, r#"{"do":"press","keys":"hyper+a"}"#).unwrap_err().contains("hyper"));
}

#[test]
fn refuses_what_a_person_could_not_do() {
    let ui = mount_plain::<Page>(());
    let click = |r: &str| go(&ui, &format!(r#"{{"do":"click","ref":"{r}"}}"#));
    assert!(click(&reference(&ui, "\"Never\"")).unwrap_err().contains("disabled"));
    let add = reference(&ui, "\"Add\"");
    click(&reference(&ui, "\"Cover\"")).unwrap();
    let refused = click(&add).unwrap_err();
    assert!(refused.contains("covered by dialog \"Sure?\""), "{refused}");
    assert!(click("e4000").unwrap_err().contains("new snapshot"));
    assert!(click("button").unwrap_err().contains("not a ref"));
}

#[test]
fn the_outline_leads_to_the_code() {
    let ui = mount_plain::<Page>(());
    let page = outline(ui.tree(), true, true);
    let add = page.lines().find(|l| l.contains("\"Add\"")).unwrap();
    assert!(add.contains("tests/pilot.rs:") && add.contains("Page") && add.contains(" size "), "{add}");
}
