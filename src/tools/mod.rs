// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;
use std::sync::Arc;

use crate::llm::ProposedAction;

pub mod account;
pub mod documentation;

pub use account::GetAccountStatus;
pub use documentation::{MarkdownDocumentation, SearchDocumentation};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub enum ToolKind {
    SearchDocumentation,
    GetAccountStatus,
}

impl TryFrom<&str> for ToolKind {
    type Error = ();

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        match name {
            "search_documentation" => Ok(Self::SearchDocumentation),
            "get_account_status" => Ok(Self::GetAccountStatus),
            _ => Err(()),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("Unknown tool: {0}")]
    UnknownTool(String),
    #[error("Invalid input for {tool}: {reason}")]
    InvalidInput { tool: String, reason: String },
}

#[async_trait::async_trait]
pub trait Tool {
    fn name(&self) -> ToolKind;
    fn validate(&self, input: &str) -> Result<Arc<dyn ApprovedAction>, String>;
}

#[async_trait::async_trait]
pub trait ApprovedAction {
    fn execute(&self) -> String;
}

#[derive(Default)]
pub struct ToolRegistry {
    tools: HashMap<ToolKind, Arc<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_tool(self, tool: impl Tool + 'static) -> Self {
        let name = tool.name();
        let tool: Arc<dyn Tool> = Arc::new(tool);

        Self {
            tools: self.tools.into_iter().chain([(name, tool)]).collect(),
        }
    }

    fn tool(&self, name: ToolKind) -> Option<Arc<dyn Tool>> {
        self.tools.get(&name).cloned()
    }

    pub fn validate(&self, proposed: ProposedAction) -> Result<Arc<dyn ApprovedAction>, ToolError> {
        let (tool_name, input) = proposed.into_parts();

        if input.trim().is_empty() {
            return Err(ToolError::InvalidInput {
                tool: tool_name,
                reason: "input cannot be empty".to_owned(),
            });
        }
        if input.len() > 500 {
            return Err(ToolError::InvalidInput {
                tool: tool_name,
                reason: "input is too long".to_owned(),
            });
        }

        let name = ToolKind::try_from(tool_name.as_str())
            .map_err(|()| ToolError::UnknownTool(tool_name.clone()))?;
        let tool = self
            .tool(name)
            .ok_or_else(|| ToolError::UnknownTool(tool_name.clone()))?;

        tool.validate(&input)
            .map_err(|reason| ToolError::InvalidInput {
                tool: tool_name,
                reason,
            })
    }
}
