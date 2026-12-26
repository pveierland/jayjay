use gpui::{App, KeyDownEvent};
use jayjay_core::shortcuts::KeyPlatform;

use super::LineEdit;
use crate::ui::input::{
    HistoryStep, next_boundary, next_word_boundary, previous_boundary, previous_word_boundary,
    sanitize_single_line,
};

#[derive(Debug, Default)]
pub struct LineEditKeyResult {
    pub handled: bool,
    pub changed: bool,
    pub copy_to_clipboard: Option<String>,
}

impl LineEditKeyResult {
    fn handled(changed: bool) -> Self {
        Self {
            handled: true,
            changed,
            copy_to_clipboard: None,
        }
    }

    fn copied(text: String, changed: bool) -> Self {
        Self {
            handled: true,
            changed,
            copy_to_clipboard: Some(text),
        }
    }
}

impl LineEdit {
    pub(crate) fn handle_key(
        &mut self,
        ev: &KeyDownEvent,
        cx: &App,
        clipboard_text: impl FnOnce() -> Option<String>,
    ) -> LineEditKeyResult {
        let key = ev.keystroke.key.as_str();
        let m = &ev.keystroke.modifiers;

        if m.secondary(cx) && !m.alt && !(m.platform && m.control) {
            match key {
                "a" => {
                    self.select_all();
                    return LineEditKeyResult::handled(false);
                }
                "v" => {
                    if let Some(text) = clipboard_text() {
                        self.replace_selection(&sanitize_single_line(&text));
                        return LineEditKeyResult::handled(true);
                    }
                    return LineEditKeyResult::handled(false);
                }
                "c" => {
                    return self
                        .selected_text()
                        .map(|text| LineEditKeyResult::copied(text, false))
                        .unwrap_or_else(|| LineEditKeyResult::handled(false));
                }
                "x" => {
                    return self
                        .selected_text()
                        .map(|text| {
                            self.replace_selection("");
                            LineEditKeyResult::copied(text, true)
                        })
                        .unwrap_or_else(|| LineEditKeyResult::handled(false));
                }
                "z" if m.shift => {
                    return LineEditKeyResult::handled(self.step_history(HistoryStep::Redo));
                }
                "z" => return LineEditKeyResult::handled(self.step_history(HistoryStep::Undo)),
                "y" if KeyPlatform::current() == KeyPlatform::Windows && !m.shift => {
                    return LineEditKeyResult::handled(self.step_history(HistoryStep::Redo));
                }
                _ => {}
            }
        }

        if m.platform && !m.alt && !m.control && matches!(key, "backspace" | "delete") {
            return LineEditKeyResult::handled(self.delete_to_start());
        }

        if m.control && !m.platform && !m.alt {
            match key {
                "a" => {
                    self.move_to(0);
                    return LineEditKeyResult::handled(false);
                }
                "e" => {
                    self.move_to(self.text.len());
                    return LineEditKeyResult::handled(false);
                }
                "u" => {
                    return LineEditKeyResult::handled(self.delete_to_start());
                }
                "k" => {
                    return LineEditKeyResult::handled(self.delete_to_end());
                }
                _ => {}
            }
        }

        let mac = KeyPlatform::current() == KeyPlatform::Mac;
        // Option edits by word on macOS; elsewhere Ctrl does, and Alt works too.
        let by_word = m.alt != m.control && !(mac && m.control);
        if by_word && !m.platform {
            match key {
                "left" if m.shift => {
                    self.select_to(previous_word_boundary(&self.text, self.cursor_offset()));
                    return LineEditKeyResult::handled(false);
                }
                "right" if m.shift => {
                    self.select_to(next_word_boundary(&self.text, self.cursor_offset()));
                    return LineEditKeyResult::handled(false);
                }
                "left" => {
                    self.move_word_left();
                    return LineEditKeyResult::handled(false);
                }
                "right" => {
                    self.move_word_right();
                    return LineEditKeyResult::handled(false);
                }
                "delete" if m.control => {
                    return LineEditKeyResult::handled(self.delete_next_word());
                }
                "backspace" | "delete" => {
                    return LineEditKeyResult::handled(self.delete_previous_word());
                }
                _ => {}
            }
        }

        if matches!(key, "home" | "end") && !m.platform && !m.alt && !(mac && m.control) {
            let offset = if key == "home" { 0 } else { self.text.len() };
            if m.shift {
                self.select_to(offset);
            } else {
                self.move_to(offset);
            }
            return LineEditKeyResult::handled(false);
        }

        if m.shift && !m.platform && !m.control && !m.alt {
            match key {
                "left" => {
                    self.select_to(previous_boundary(&self.text, self.cursor_offset()));
                    return LineEditKeyResult::handled(false);
                }
                "right" => {
                    self.select_to(next_boundary(&self.text, self.cursor_offset()));
                    return LineEditKeyResult::handled(false);
                }
                _ => {}
            }
        }

        if m.platform || m.control || m.alt {
            return LineEditKeyResult::default();
        }

        self.handle_plain_key(ev, key)
    }

    fn handle_plain_key(&mut self, ev: &KeyDownEvent, key: &str) -> LineEditKeyResult {
        match key {
            "left" => {
                self.move_left();
                LineEditKeyResult::handled(false)
            }
            "right" => {
                self.move_right();
                LineEditKeyResult::handled(false)
            }
            "backspace" => LineEditKeyResult::handled(self.backspace()),
            "delete" => LineEditKeyResult::handled(self.delete()),
            _ => {
                if let Some(c) = ev.keystroke.key_char.as_ref()
                    && !c.is_empty()
                    && c.chars().all(|ch| !ch.is_control())
                {
                    self.replace_selection(c);
                    return LineEditKeyResult::handled(true);
                }
                LineEditKeyResult::default()
            }
        }
    }
}
