//! The editing keys of text, whichever key the hand reaches for.
//!
//! On a Mac, ⌘A, ⌘C, ⌘V, ⌘X, ⌘Z select, copy, paste, cut and undo in a
//! text field; egui reads Ctrl+A there as Emacs does (to the start of the
//! line) and Ctrl+C, Ctrl+V as nothing. Hands used to Windows or Linux, or
//! a PC keyboard plugged into the Mac, press Ctrl: while a text field or
//! the script editor has the keys, [`ctrl_as_command`] makes those Ctrl
//! keys the ⌘ ones, before egui reads the frame's input. Elsewhere (the
//! map, the graph) Ctrl keeps its own meaning.
//!
//! [`for_text`] is Edit ▸ Undo, Redo and Select All, picked in the menu
//! while text has the keys: they act on the text, as the keys do, rather
//! than on the map.

use egui::{Event, Key, Modifiers};

/// The keys of an editing command, ⌘ (Ctrl elsewhere) held.
fn command(key: Key, shift: bool) -> Event {
    // As the window gives ⌘ on a Mac (⌘ and the command), Ctrl elsewhere.
    let modifiers = if cfg!(target_os = "macos") { Modifiers { shift, ..Modifiers::MAC_CMD | Modifiers::COMMAND } } else { Modifiers { shift, ..Modifiers::COMMAND } };
    Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers }
}

/// On macOS, while text has the keys (`typing`), Ctrl+A, Ctrl+Z,
/// Ctrl+Shift+Z and Ctrl+Y become ⌘A, ⌘Z, ⌘⇧Z and ⌘⇧Z, and Ctrl+C, Ctrl+X
/// and Ctrl+V copy, cut and paste (`clipboard` gives what is pasted).
pub fn ctrl_as_command(typing: bool, events: &mut Vec<Event>, clipboard: impl Fn() -> Option<String>) {
    if !typing || !cfg!(target_os = "macos") {
        return;
    }
    let mut out = Vec::with_capacity(events.len());
    for e in events.drain(..) {
        match e {
            Event::Key { key, pressed, repeat, modifiers, .. } if modifiers.ctrl && !modifiers.mac_cmd && !modifiers.alt && matches!(key, Key::A | Key::C | Key::V | Key::X | Key::Z | Key::Y) => {
                if !pressed {
                    continue;
                }
                match key {
                    Key::C => out.push(Event::Copy),
                    Key::X => out.push(Event::Cut),
                    Key::V => {
                        if let Some(text) = clipboard() {
                            out.push(Event::Paste(text));
                        }
                    }
                    Key::Y => out.push(command(Key::Z, true)),
                    _ => out.push(match command(key, modifiers.shift) {
                        Event::Key { key, physical_key, pressed, modifiers, .. } => Event::Key { key, physical_key, pressed, repeat, modifiers },
                        e => e,
                    }),
                }
            }
            e => out.push(e),
        }
    }
    *events = out;
}

/// What Edit ▸ Undo, Redo or Select All does to the text that has the
/// keys: the events of their keys, for the next frame.
pub fn for_text(picked: &crate::menu::Command) -> Option<Event> {
    use crate::menu::Command;
    match picked {
        Command::Undo => Some(command(Key::Z, false)),
        Command::Redo => Some(command(Key::Z, true)),
        Command::SelectAll => Some(command(Key::A, false)),
        _ => None,
    }
}

/// What is on the system's clipboard, as text.
pub fn clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        arboard::Clipboard::new().ok()?.get_text().ok()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn ctrl(key: Key) -> Event {
        Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers: Modifiers::CTRL }
    }

    /// Ctrl's editing keys become ⌘'s while text is typed, and only then.
    #[test]
    fn ctrl_edits_text_as_command_does() {
        let mut events = vec![ctrl(Key::A), ctrl(Key::C), ctrl(Key::V), ctrl(Key::G)];
        ctrl_as_command(false, &mut events, || Some("x".into()));
        assert_eq!(events.len(), 4, "untouched outside text");
        ctrl_as_command(true, &mut events, || Some("pasted".into()));
        if cfg!(target_os = "macos") {
            assert!(matches!(events[0], Event::Key { key: Key::A, modifiers, .. } if modifiers.mac_cmd && modifiers.command && !modifiers.ctrl));
            assert_eq!(events[1], Event::Copy);
            assert_eq!(events[2], Event::Paste("pasted".into()));
            assert_eq!(events[3], ctrl(Key::G), "other keys left alone");
        }
    }

    /// In the script editor's text, Ctrl+A (on a Mac) or ⌘A chooses all of
    /// it, and what is typed then replaces it.
    #[test]
    fn select_all_in_a_text_editor_replaces_it() {
        for mods in [Modifiers::COMMAND, Modifiers::CTRL] {
            let mut h = Harness::builder().with_size(egui::vec2(400.0, 200.0)).with_accessibility_check(false).build_ui_state(
                |ui, text: &mut String| {
                    ui.add(egui::TextEdit::multiline(text).code_editor().lock_focus(true));
                },
                "let a = 1\nlet b = 2".to_owned(),
            );
            h.run();
            h.get_by_role(egui::accesskit::Role::MultilineTextInput).click();
            h.run();
            // As the app's raw input hook does with each frame's input.
            let mut events = vec![Event::Key { key: Key::A, physical_key: Some(Key::A), pressed: true, repeat: false, modifiers: mods }];
            let typing = h.ctx.egui_wants_keyboard_input();
            ctrl_as_command(typing, &mut events, || None);
            for e in events {
                h.event(e);
            }
            h.run();
            h.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text("x");
            h.run();
            if mods == Modifiers::COMMAND || cfg!(target_os = "macos") {
                assert_eq!(h.state(), "x", "{mods:?}: all of it replaced");
            }
        }
    }
}
