// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

mod error;
mod fanout;
mod terminal;

pub use error::OutputError;
pub use fanout::FanoutOutput;
pub use terminal::TerminalOutput;

#[async_trait::async_trait]
pub trait AssistantOutput: Send + Sync {
    async fn send(&self, message: &str) -> Result<(), OutputError>;
}
