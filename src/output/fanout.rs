// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use super::{AssistantOutput, OutputError};

/// Delivers every answer to each registered output adapter.
pub struct FanoutOutput {
    outputs: Vec<Arc<dyn AssistantOutput>>,
}

impl FanoutOutput {
    pub fn new(outputs: Vec<Arc<dyn AssistantOutput>>) -> Self {
        Self { outputs }
    }
}

#[async_trait::async_trait]
impl AssistantOutput for FanoutOutput {
    async fn send(&self, message: &str) -> Result<(), OutputError> {
        for output in &self.outputs {
            output.send(message).await?;
        }
        Ok(())
    }
}
