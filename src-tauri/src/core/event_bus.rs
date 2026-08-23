//! Bus de eventos interno de EVA.
//!
//! Permite publicar eventos y que distintos módulos
//! se suscriban a ellos sin conocerse directamente.

use std::sync::{
    mpsc::{self, Receiver, Sender},
    Arc, Mutex,
};

use super::events::EvaEvent;

#[derive(Clone, Default)]
pub struct EventBus {
    subscribers: Arc<Mutex<Vec<Sender<EvaEvent>>>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self) -> Receiver<EvaEvent> {
        let (sender, receiver) = mpsc::channel();

        match self.subscribers.lock() {
            Ok(mut subscribers) => {
                subscribers.push(sender);
            }
            Err(error) => {
                eprintln!("[EVA][EVENT BUS] Error al suscribirse: {error}");
            }
        }

        receiver
    }

    pub fn publish(&self, event: EvaEvent) {
        match self.subscribers.lock() {
            Ok(mut subscribers) => {
                subscribers.retain(|subscriber| {
                    subscriber.send(event.clone()).is_ok()
                });
            }
            Err(error) => {
                eprintln!("[EVA][EVENT BUS] Error publicando evento: {error}");
            }
        }
    }
}