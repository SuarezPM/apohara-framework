use std::sync::mpsc::Sender;

pub struct NotificationHook;

#[derive(Debug, Clone)]
pub struct Notification {
    pub level: NotificationLevel,
    pub message: String,
    pub source: String,
}

#[derive(Debug, Clone)]
pub enum NotificationLevel {
    Info,
    Warning,
    Error,
    Debug,
}

impl NotificationHook {
    pub fn send(_notification: &Notification, _tx: &Sender<Notification>) -> Result<(), String> {
        // TODO: Implement notification sending
        Ok(())
    }
}

pub fn notification(notif: &Notification, tx: &Sender<Notification>) -> Result<(), String> {
    NotificationHook::send(notif, tx)
}