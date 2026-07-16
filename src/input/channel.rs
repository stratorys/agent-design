// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use tokio::sync::{Mutex, mpsc};

use super::{UserInput, UserInputError};

/// A single message source backed by all registered input adapters.
pub struct ChannelInput {
    receiver: Mutex<mpsc::Receiver<String>>,
}

impl ChannelInput {
    pub fn new(receiver: mpsc::Receiver<String>) -> Self {
        Self {
            receiver: Mutex::new(receiver),
        }
    }
}

#[async_trait::async_trait]
impl UserInput for ChannelInput {
    async fn next_message(&self) -> Result<Option<String>, UserInputError> {
        Ok(self.receiver.lock().await.recv().await)
    }
}

/// Forward messages from an input adapter into the application's shared input
/// queue.
pub fn forward_input(input: Arc<dyn UserInput>, sender: mpsc::Sender<String>) {
    tokio::spawn(async move {
        loop {
            match input.next_message().await {
                Ok(Some(message)) => {
                    if sender.send(message).await.is_err() {
                        break;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    eprintln!("Input error: {error}");
                    break;
                }
            }
        }
    });
}
