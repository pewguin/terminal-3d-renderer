use std::collections::VecDeque;
use std::fmt::Display;
use std::time::Duration;
use termion::event::Key;
use crate::interface::parsing::command_parser::{CommandKind, parse};

#[derive(Debug)]
pub struct Input {
    command: String,
    history: VecDeque<String>,
    current_history: usize,
}

impl Input {
    pub fn new() -> Self {
        Self {
            command: String::with_capacity(16),
            history: VecDeque::with_capacity(20),
            current_history: 0,
        }
    }

    pub fn process_key(&mut self, k: Key) -> Option<Result<(Option<u32>, CommandKind), String>> {
        if let Key::Char(c) = k {
            if c == '\n' {
                let res = Some(parse(&self.command));
                self.history.push_front(std::mem::take(&mut self.command));
                return res;
            } else {
                self.command.push(c);
            }
        } else if let Key::Ctrl(c) = k {
            if c == 'c' {
            }
        } else if matches!(k, Key::Backspace) {
            self.command.pop();
        } else if matches!(k, Key::Up) {
            if self.history.len() == 0 {
                return None;
            }
            if self.current_history < self.history.len() {
                self.current_history += 1;
            }
            self.command = self.get_history(self.current_history);
        } else if matches!(k, Key::Down) {
            self.current_history = self.current_history.max(1) - 1;
            if self.current_history == 0 {
                self.command = String::new();
            } else {
                self.command = self.get_history(self.current_history);
            }
        }
        None
    }

    fn add_history(&mut self, line: String) {
        if self.history.len() > self.history.capacity() {
            self.history.pop_back();
        }
        self.history.push_front(line);
    }

    fn get_history(&self, i: usize) -> String {
        self.history.get(i.max(1) - 1).unwrap().clone()
    }
}

impl Display for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.command.as_str())
    }
}
