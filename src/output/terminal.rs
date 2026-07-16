// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::io::Write;

use super::{AssistantOutput, OutputError};

/// Sends assistant answers to the terminal.
pub struct TerminalOutput;

#[async_trait::async_trait]
impl AssistantOutput for TerminalOutput {
    async fn send(&self, message: &str) -> Result<(), OutputError> {
        let mut stdout = std::io::stdout().lock();
        writeln!(stdout, "Agent: {message}")?;
        Ok(())
    }
}
