// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

mod error;
mod terminal;

pub use error::UserInputError;
pub use terminal::TerminalInput;

#[async_trait::async_trait]
pub trait UserInput: Send + Sync {
    async fn next_message(&self) -> Result<Option<String>, UserInputError>;
}
