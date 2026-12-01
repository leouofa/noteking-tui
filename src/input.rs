use crossterm::event::KeyCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Insert,
    Normal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingOp {
    Delete,
    Replace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    /// Key was consumed (e.g. cursor movement, mode switch, pending operator).
    Unchanged,
    /// Key was consumed and the underlying text buffer changed.
    TextChanged,
    /// Key was not handled by TextInput (e.g. Esc in Normal mode, Enter, Tab).
    Passthrough,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextInput {
    text: String,
    cursor: usize,
    mode: InputMode,
    pending: Option<PendingOp>,
}

impl Default for TextInput {
    fn default() -> Self {
        Self::new("")
    }
}

impl TextInput {
    pub fn new(initial: impl Into<String>) -> Self {
        let text = initial.into();
        let cursor = text.chars().count();
        Self {
            text,
            cursor,
            mode: InputMode::Insert,
            pending: None,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn mode(&self) -> InputMode {
        self.mode
    }

    pub fn pending(&self) -> Option<PendingOp> {
        self.pending
    }

    pub fn clear_pending(&mut self) {
        self.pending = None;
    }

    fn char_len(&self) -> usize {
        self.text.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len())
    }

    /// Slices the text around the current cursor into `(before, char_at_cursor, after)`.
    pub fn split_at_cursor(&self) -> (&str, Option<char>, &str) {
        let mut iter = self.text.char_indices();
        match iter.nth(self.cursor) {
            Some((start, ch)) => {
                let end = start + ch.len_utf8();
                (&self.text[..start], Some(ch), &self.text[end..])
            }
            None => (&self.text, None, ""),
        }
    }

    fn clamp_normal_cursor(&mut self) {
        let len = self.char_len();
        if len == 0 {
            self.cursor = 0;
        } else if self.cursor >= len {
            self.cursor = len - 1;
        }
    }

    fn delete_char_range(&mut self, start_char: usize, end_char: usize) -> bool {
        if start_char >= end_char {
            return false;
        }
        let start_byte = self.byte_index(start_char);
        let end_byte = self.byte_index(end_char);
        self.text.replace_range(start_byte..end_byte, "");
        true
    }

    fn char_class(c: char) -> u8 {
        if c.is_whitespace() {
            0
        } else if c.is_alphanumeric() || c == '_' {
            1
        } else {
            2
        }
    }

    fn next_word_boundary(&self, from: usize) -> usize {
        let chars: Vec<char> = self.text.chars().collect();
        let len = chars.len();
        if from >= len {
            return len;
        }

        let mut i = from;
        let start_class = Self::char_class(chars[i]);
        if start_class != 0 {
            while i < len && Self::char_class(chars[i]) == start_class {
                i += 1;
            }
        }
        while i < len && chars[i].is_whitespace() {
            i += 1;
        }
        i
    }

    fn prev_word_boundary(&self, from: usize) -> usize {
        let chars: Vec<char> = self.text.chars().collect();
        if from == 0 || chars.is_empty() {
            return 0;
        }

        let mut i = (from - 1).min(chars.len() - 1);
        while i > 0 && chars[i].is_whitespace() {
            i -= 1;
        }
        let target_class = Self::char_class(chars[i]);
        if target_class != 0 {
            while i > 0 && Self::char_class(chars[i - 1]) == target_class {
                i -= 1;
            }
        }
        i
    }

    pub fn handle_key(&mut self, key: KeyCode) -> KeyOutcome {
        match self.mode {
            InputMode::Insert => self.handle_insert_key(key),
            InputMode::Normal => self.handle_normal_key(key),
        }
    }

    fn handle_insert_key(&mut self, key: KeyCode) -> KeyOutcome {
        let len = self.char_len();
        match key {
            KeyCode::Esc => {
                self.mode = InputMode::Normal;
                self.pending = None;
                self.clamp_normal_cursor();
                KeyOutcome::Unchanged
            }
            KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                KeyOutcome::Unchanged
            }
            KeyCode::Right => {
                if self.cursor < len {
                    self.cursor += 1;
                }
                KeyOutcome::Unchanged
            }
            KeyCode::Home => {
                self.cursor = 0;
                KeyOutcome::Unchanged
            }
            KeyCode::End => {
                self.cursor = len;
                KeyOutcome::Unchanged
            }
            KeyCode::Char(c) => {
                let idx = self.byte_index(self.cursor);
                self.text.insert(idx, c);
                self.cursor += 1;
                KeyOutcome::TextChanged
            }
            KeyCode::Backspace => {
                if self.cursor > 0 {
                    let start = self.byte_index(self.cursor - 1);
                    let end = self.byte_index(self.cursor);
                    self.text.replace_range(start..end, "");
                    self.cursor -= 1;
                    KeyOutcome::TextChanged
                } else {
                    KeyOutcome::Unchanged
                }
            }
            KeyCode::Delete => {
                if self.cursor < len {
                    self.delete_char_range(self.cursor, self.cursor + 1);
                    KeyOutcome::TextChanged
                } else {
                    KeyOutcome::Unchanged
                }
            }
            _ => KeyOutcome::Passthrough,
        }
    }

    fn handle_normal_key(&mut self, key: KeyCode) -> KeyOutcome {
        if let Some(op) = self.pending.take() {
            return match op {
                PendingOp::Replace => match key {
                    KeyCode::Char(c) => {
                        let len = self.char_len();
                        if self.cursor < len {
                            let start = self.byte_index(self.cursor);
                            let end = self.byte_index(self.cursor + 1);
                            let mut buf = [0u8; 4];
                            let s = c.encode_utf8(&mut buf);
                            self.text.replace_range(start..end, s);
                            KeyOutcome::TextChanged
                        } else {
                            KeyOutcome::Unchanged
                        }
                    }
                    KeyCode::Esc => KeyOutcome::Unchanged,
                    _ => KeyOutcome::Unchanged,
                },
                PendingOp::Delete => {
                    let len = self.char_len();
                    match key {
                        KeyCode::Char('d') => {
                            if !self.text.is_empty() {
                                self.text.clear();
                                self.cursor = 0;
                                KeyOutcome::TextChanged
                            } else {
                                KeyOutcome::Unchanged
                            }
                        }
                        KeyCode::Char('w') => {
                            let end = self.next_word_boundary(self.cursor);
                            if self.delete_char_range(self.cursor, end) {
                                self.clamp_normal_cursor();
                                KeyOutcome::TextChanged
                            } else {
                                KeyOutcome::Unchanged
                            }
                        }
                        KeyCode::Char('b') => {
                            let start = self.prev_word_boundary(self.cursor);
                            if self.delete_char_range(start, self.cursor) {
                                self.cursor = start;
                                self.clamp_normal_cursor();
                                KeyOutcome::TextChanged
                            } else {
                                KeyOutcome::Unchanged
                            }
                        }
                        KeyCode::Char('$') | KeyCode::End => {
                            if self.delete_char_range(self.cursor, len) {
                                self.clamp_normal_cursor();
                                KeyOutcome::TextChanged
                            } else {
                                KeyOutcome::Unchanged
                            }
                        }
                        KeyCode::Char('0') | KeyCode::Home => {
                            if self.delete_char_range(0, self.cursor) {
                                self.cursor = 0;
                                KeyOutcome::TextChanged
                            } else {
                                KeyOutcome::Unchanged
                            }
                        }
                        _ => KeyOutcome::Unchanged,
                    }
                }
            };
        }

        let len = self.char_len();
        match key {
            // Mode switching
            KeyCode::Char('i') => {
                self.mode = InputMode::Insert;
                KeyOutcome::Unchanged
            }
            KeyCode::Char('a') => {
                self.mode = InputMode::Insert;
                if len > 0 {
                    self.cursor = (self.cursor + 1).min(len);
                }
                KeyOutcome::Unchanged
            }
            KeyCode::Char('I') => {
                self.cursor = 0;
                self.mode = InputMode::Insert;
                KeyOutcome::Unchanged
            }
            KeyCode::Char('A') => {
                self.cursor = len;
                self.mode = InputMode::Insert;
                KeyOutcome::Unchanged
            }

            // Navigation
            KeyCode::Char('h') | KeyCode::Left => {
                self.cursor = self.cursor.saturating_sub(1);
                KeyOutcome::Unchanged
            }
            KeyCode::Char('l') | KeyCode::Right => {
                if len > 0 && self.cursor + 1 < len {
                    self.cursor += 1;
                }
                KeyOutcome::Unchanged
            }
            KeyCode::Char('0') | KeyCode::Home => {
                self.cursor = 0;
                KeyOutcome::Unchanged
            }
            KeyCode::Char('$') | KeyCode::End => {
                self.cursor = len.saturating_sub(1);
                KeyOutcome::Unchanged
            }
            KeyCode::Char('w') => {
                if len > 0 {
                    let next = self.next_word_boundary(self.cursor);
                    self.cursor = next.min(len - 1);
                }
                KeyOutcome::Unchanged
            }
            KeyCode::Char('b') => {
                self.cursor = self.prev_word_boundary(self.cursor);
                KeyOutcome::Unchanged
            }

            // Editing
            KeyCode::Char('x') | KeyCode::Delete => {
                if self.cursor < len && self.delete_char_range(self.cursor, self.cursor + 1) {
                    self.clamp_normal_cursor();
                    KeyOutcome::TextChanged
                } else {
                    KeyOutcome::Unchanged
                }
            }
            KeyCode::Char('D') => {
                if self.delete_char_range(self.cursor, len) {
                    self.clamp_normal_cursor();
                    KeyOutcome::TextChanged
                } else {
                    KeyOutcome::Unchanged
                }
            }
            KeyCode::Char('r') => {
                if len > 0 {
                    self.pending = Some(PendingOp::Replace);
                }
                KeyOutcome::Unchanged
            }
            KeyCode::Char('d') => {
                self.pending = Some(PendingOp::Delete);
                KeyOutcome::Unchanged
            }

            _ => KeyOutcome::Passthrough,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_mode_cursor_navigation_and_editing() {
        let mut input = TextInput::new("helo");
        assert_eq!(input.mode(), InputMode::Insert);
        assert_eq!(input.cursor(), 4);

        // Move left twice and insert 'l'
        input.handle_key(KeyCode::Left);
        input.handle_key(KeyCode::Left);
        assert_eq!(input.cursor(), 2);
        assert_eq!(
            input.handle_key(KeyCode::Char('l')),
            KeyOutcome::TextChanged
        );
        assert_eq!(input.as_str(), "hello");
        assert_eq!(input.cursor(), 3);

        // Home / End / Delete / Backspace
        input.handle_key(KeyCode::Home);
        assert_eq!(input.cursor(), 0);
        input.handle_key(KeyCode::Delete);
        assert_eq!(input.as_str(), "ello");

        input.handle_key(KeyCode::End);
        assert_eq!(input.cursor(), 4);
        input.handle_key(KeyCode::Backspace);
        assert_eq!(input.as_str(), "ell");
    }

    #[test]
    fn test_utf8_cursor_safety() {
        let mut input = TextInput::new("a🦀b");
        assert_eq!(input.cursor(), 3);
        input.handle_key(KeyCode::Left);
        assert_eq!(input.split_at_cursor(), ("a🦀", Some('b'), ""));
        input.handle_key(KeyCode::Left);
        assert_eq!(input.split_at_cursor(), ("a", Some('🦀'), "b"));
        input.handle_key(KeyCode::Char('!'));
        assert_eq!(input.as_str(), "a!🦀b");
    }

    #[test]
    fn test_vim_mode_switching_and_motions() {
        let mut input = TextInput::new("one two three");
        assert_eq!(input.handle_key(KeyCode::Esc), KeyOutcome::Unchanged);
        assert_eq!(input.mode(), InputMode::Normal);
        assert_eq!(input.cursor(), 12); // 'e'

        // Esc in Normal mode passes through to close modal
        assert_eq!(input.handle_key(KeyCode::Esc), KeyOutcome::Passthrough);

        // 0, w, b, $, h, l
        input.handle_key(KeyCode::Char('0'));
        assert_eq!(input.cursor(), 0);
        input.handle_key(KeyCode::Char('w'));
        assert_eq!(input.cursor(), 4); // 't' in "two"
        input.handle_key(KeyCode::Char('w'));
        assert_eq!(input.cursor(), 8); // 't' in "three"
        input.handle_key(KeyCode::Char('b'));
        assert_eq!(input.cursor(), 4); // 't' in "two"
        input.handle_key(KeyCode::Char('$'));
        assert_eq!(input.cursor(), 12);
        input.handle_key(KeyCode::Char('h'));
        assert_eq!(input.cursor(), 11);
        input.handle_key(KeyCode::Char('l'));
        assert_eq!(input.cursor(), 12);

        // i, a, I, A
        input.handle_key(KeyCode::Char('0'));
        input.handle_key(KeyCode::Char('i'));
        assert_eq!(input.mode(), InputMode::Insert);
        assert_eq!(input.cursor(), 0);

        input.handle_key(KeyCode::Esc);
        input.handle_key(KeyCode::Char('a'));
        assert_eq!(input.mode(), InputMode::Insert);
        assert_eq!(input.cursor(), 1);

        input.handle_key(KeyCode::Esc);
        input.handle_key(KeyCode::Char('I'));
        assert_eq!(input.mode(), InputMode::Insert);
        assert_eq!(input.cursor(), 0);

        input.handle_key(KeyCode::Esc);
        input.handle_key(KeyCode::Char('A'));
        assert_eq!(input.mode(), InputMode::Insert);
        assert_eq!(input.cursor(), 13);
    }

    #[test]
    fn test_vim_normal_editing_operators() {
        let mut input = TextInput::new("alpha beta gamma");
        input.handle_key(KeyCode::Esc);
        input.handle_key(KeyCode::Char('0'));

        // r<char>
        input.handle_key(KeyCode::Char('r'));
        assert_eq!(input.pending(), Some(PendingOp::Replace));
        input.handle_key(KeyCode::Char('A'));
        assert_eq!(input.as_str(), "Alpha beta gamma");
        assert_eq!(input.pending(), None);

        // x
        input.handle_key(KeyCode::Char('x'));
        assert_eq!(input.as_str(), "lpha beta gamma");

        // dw
        input.handle_key(KeyCode::Char('d'));
        input.handle_key(KeyCode::Char('w'));
        assert_eq!(input.as_str(), "beta gamma");

        // db from 'g' in "gamma"
        input.handle_key(KeyCode::Char('w'));
        input.handle_key(KeyCode::Char('d'));
        input.handle_key(KeyCode::Char('b'));
        assert_eq!(input.as_str(), "gamma");

        // D (delete to end)
        input.handle_key(KeyCode::Char('l'));
        input.handle_key(KeyCode::Char('l'));
        input.handle_key(KeyCode::Char('D'));
        assert_eq!(input.as_str(), "ga");

        // d0
        input.handle_key(KeyCode::Char('$'));
        input.handle_key(KeyCode::Char('d'));
        input.handle_key(KeyCode::Char('0'));
        assert_eq!(input.as_str(), "a");

        // dd
        input.handle_key(KeyCode::Char('d'));
        input.handle_key(KeyCode::Char('d'));
        assert_eq!(input.as_str(), "");
        assert_eq!(input.cursor(), 0);
    }
}
