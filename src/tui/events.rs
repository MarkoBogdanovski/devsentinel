use crossterm::event::{self, KeyEvent, MouseEvent};
use std::time::Duration;

pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    Resize,
    Tick,
}

pub struct EventHandler;

impl EventHandler {
    pub fn new() -> Self {
        Self
    }

    pub async fn next_event(&self) -> Option<Event> {
        let timeout = Duration::from_millis(100);

        if crossterm::event::poll(timeout).ok()? {
            match crossterm::event::read().ok()? {
                event::Event::Key(key) => Some(Event::Key(key)),
                event::Event::Mouse(mouse) => Some(Event::Mouse(mouse)),
                event::Event::Resize(_, _) => Some(Event::Resize),
                _ => None,
            }
        } else {
            Some(Event::Tick)
        }
    }
}

impl Default for EventHandler {
    fn default() -> Self {
        Self::new()
    }
}
