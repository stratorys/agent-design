// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::io::Write;

use tokio::io::{AsyncBufReadExt, BufReader, Lines, Stdin};
use tokio::sync::Mutex;

use super::{UserInput, UserInputError};

pub struct TerminalInput {
    lines: Mutex<Lines<BufReader<Stdin>>>,
}

impl TerminalInput {
    pub fn new() -> Self {
        Self {
            lines: Mutex::new(BufReader::new(tokio::io::stdin()).lines()),
        }
    }
}

#[async_trait::async_trait]
impl UserInput for TerminalInput {
    async fn next_message(&self) -> Result<Option<String>, UserInputError> {
        print!("You: ");
        std::io::stdout().flush()?;

        self.lines
            .lock()
            .await
            .next_line()
            .await
            .map(|message| message.map(|message| message.trim().to_owned()))
            .map_err(UserInputError::from)
    }
}
