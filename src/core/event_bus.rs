use crate::core::models::AppEvent;
use tokio::sync::mpsc::UnboundedSender;

pub struct EventBus {
    sender: UnboundedSender<AppEvent>,
}

impl EventBus {
    pub fn new(sender: UnboundedSender<AppEvent>) -> Self {
        Self { sender }
    }

    pub fn emit(&self, event: AppEvent) {
        let _ = self.sender.send(event);
    }
}

impl Clone for EventBus {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}
