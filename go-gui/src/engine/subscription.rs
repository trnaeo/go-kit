use std::hash::{Hash, Hasher};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;

use iced::futures::channel::mpsc::Sender as FuturesSender;
use iced::futures::{SinkExt, StreamExt};
use iced::Subscription;
use libgo_engine::GtpResponse;

use crate::engine::EngineSlot;
use crate::messages::Message;

/// Key identifying an active engine slot subscription.
#[derive(Clone)]
pub struct EngineSubKey {
    pub slot: EngineSlot,
    pub receiver: Arc<Mutex<Receiver<GtpResponse>>>,
}

impl PartialEq for EngineSubKey {
    fn eq(&self, other: &Self) -> bool {
        self.slot == other.slot && Arc::ptr_eq(&self.receiver, &other.receiver)
    }
}

impl Eq for EngineSubKey {}

impl Hash for EngineSubKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.slot.hash(state);
        (Arc::as_ptr(&self.receiver) as usize).hash(state);
    }
}

/// Bridges an active engine's `mpsc::Receiver<GtpResponse>` into an `iced::Subscription`.
pub fn engine_subscription(
    slot: EngineSlot,
    receiver: Arc<Mutex<Receiver<GtpResponse>>>,
) -> Subscription<Message> {
    let key = EngineSubKey { slot, receiver };

    Subscription::run_with(key, |key| {
        let slot = key.slot;
        let receiver_clone = Arc::clone(&key.receiver);

        iced::stream::channel(100, move |mut output: FuturesSender<Message>| async move {
            let (futures_tx, mut futures_rx) = iced::futures::channel::mpsc::unbounded();

            let worker = thread::Builder::new()
                .name(format!("gtp-sub-bridge-{}", slot.label()))
                .spawn(move || {
                    loop {
                        let response_opt = {
                            if let Ok(rx) = receiver_clone.lock() {
                                rx.recv().ok()
                            } else {
                                None
                            }
                        };

                        match response_opt {
                            Some(resp) => {
                                if futures_tx.unbounded_send(resp).is_err() {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                });

            while let Some(resp) = futures_rx.next().await {
                if output
                    .send(Message::EngineResponse(slot, resp))
                    .await
                    .is_err()
                {
                    break;
                }
            }

            // Notify application that the engine process/stream has disconnected
            let _ = output.send(Message::EngineDisconnected(slot)).await;

            if let Ok(handle) = worker {
                let _ = handle.join();
            }
        })
    })
}
