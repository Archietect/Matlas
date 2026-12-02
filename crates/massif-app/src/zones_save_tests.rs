//! Saving Paint terrain's zones under a name, driven as a user does in the
//! whole app: the save button opens the menu, a click into its field to
//! type, letters that are also shortcuts (R, L, W, A, S, D) typed into it,
//! Enter saves, Escape leaves without saving. A tester could not save: the
//! menu closed on the click into its field.

use super::tests::{click_on, harness_with};
use super::*;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn paint_zones() -> Harness<'static, MassifApp> {
    let mut h = harness_with(ThemeChoice::Dark, 1.0);
    h.run_steps(3);
    {
        let app = h.state_mut();
        app.tools.select(Tool::PaintTerrain);
        app.tools.zones_left = true;
        let mut rules = massif_core::paint_rules::ZoneRules::default();
        rules.make_custom();
        app.doc.world.meta.paint_rules = Some(rules);
    }
    h.run_steps(5);
    h
}

/// The zones' save button, Tool Settings scrolled down to show it.
fn save_button(h: &mut Harness<'_, MassifApp>) -> egui::Pos2 {
    for _ in 0..40 {
        let shown = h.query_all_by_label(&theme::glyph(Icon::Save).to_string()).map(|n| n.rect().center()).find(|c| c.x < 300.0 && c.y > 360.0 && c.y < 620.0);
        if let Some(c) = shown {
            return c;
        }
        h.event(Event::PointerMoved(egui::pos2(140.0, 520.0)));
        h.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -60.0), modifiers: Modifiers::NONE, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel });
        h.run_steps(3);
    }
    panic!("the zones' save button shown")
}

fn field(h: &Harness<'_, MassifApp>) -> Option<egui::Pos2> {
    // The text field just under the menu's title.
    let title = h.query_by_label("Save these zones as")?.rect();
    h.query_all_by_role(Role::TextInput).map(|n| n.rect()).filter(|r| r.top() >= title.bottom() - 1.0 && r.top() < title.bottom() + 40.0 && r.left() < title.right()).map(|r| r.center()).next()
}

/// Each letter pressed as a keyboard does: the key, its text, the key up.
fn type_keys(h: &mut Harness<'_, MassifApp>, text: &str) {
    for c in text.chars() {
        let key = Key::from_name(&c.to_uppercase().to_string());
        if let Some(key) = key {
            h.event(Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: Modifiers::NONE });
        }
        h.event(Event::Text(c.to_string()));
        if let Some(key) = key {
            h.event(Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers: Modifiers::NONE });
        }
        h.step();
    }
    h.run_steps(2);
}

fn press(h: &mut Harness<'_, MassifApp>, key: Key) {
    h.event(Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: Modifiers::NONE });
    h.event(Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers: Modifiers::NONE });
    h.run_steps(3);
}

#[test]
fn zones_are_saved_under_a_typed_name() {
    let mut h = paint_zones();
    let button = save_button(&mut h);
    click_on(&mut h, button, PointerButton::Primary);
    let at = field(&h).expect("the save menu opened");
    // Clicking into the field to type: the menu stays.
    click_on(&mut h, at, PointerButton::Primary);
    assert!(field(&h).is_some(), "the menu stays open when its field is clicked into");
    type_keys(&mut h, "Wild lands");
    assert!(field(&h).is_some(), "the menu stays open while typing");
    assert_eq!(h.state().tools.tool, Tool::PaintTerrain, "letters typed are not shortcuts");
    press(&mut h, Key::Enter);
    assert!(field(&h).is_none(), "Enter saves and closes");
    let names: Vec<&str> = h.state().tools.saved_zones.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Wild lands"]);

    // Opened again: the name offered is the zones' own, typing replaces it,
    // Escape leaves without saving.
    h.run_steps(5);
    let button = save_button(&mut h);
    click_on(&mut h, button, PointerButton::Primary);
    assert!(field(&h).is_some(), "opened again");
    type_keys(&mut h, "Other");
    press(&mut h, Key::Escape);
    assert!(field(&h).is_none(), "Escape closes");
    assert_eq!(h.state().tools.saved_zones.len(), 1, "nothing saved on Escape");

    // Typed into at once, without a click, and saved with the button.
    h.run_steps(5);
    let button = save_button(&mut h);
    click_on(&mut h, button, PointerButton::Primary);
    assert!(field(&h).is_some(), "opened a third time");
    type_keys(&mut h, "Dry");
    let save = h.get_by_label("Save").rect().center();
    click_on(&mut h, save, PointerButton::Primary);
    let names: Vec<&str> = h.state().tools.saved_zones.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Wild lands", "Dry"]);
}
