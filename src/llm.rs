// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    #[error("LLM request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("LLM returned no choices")]
    EmptyResponse,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LlmPromptRole {
    System,
    User,
    Assistant,
}

#[derive(Clone, Serialize)]
pub struct LlmPrompt {
    role: LlmPromptRole,
    content: String,
}

impl LlmPrompt {
    pub fn new(role: LlmPromptRole, content: String) -> Self {
        Self { role, content }
    }
}

pub struct LlmPromptRequest(Vec<LlmPrompt>);

impl LlmPromptRequest {
    pub fn new(prompts: Vec<LlmPrompt>) -> Self {
        Self(prompts)
    }

    pub fn into_prompts(self) -> Vec<LlmPrompt> {
        self.0
    }
}

pub struct ProposedAction {
    tool: String,
    input: String,
}

impl ProposedAction {
    pub(crate) fn into_parts(self) -> (String, String) {
        (self.tool, self.input)
    }
}

pub enum LlmPromptResponse {
    Answer(String),
    Action {
        request: String,
        action: ProposedAction,
    },
}

impl LlmPromptResponse {
    pub fn from_content(content: String) -> Self {
        let Ok(response) = serde_json::from_str::<LlmResponseBody>(&content) else {
            return Self::Answer(content);
        };

        if let Some(answer) = response.answer {
            return Self::Answer(answer);
        }
        if let (Some(tool), Some(input)) = (response.tool, response.input) {
            return Self::Action {
                request: content,
                action: ProposedAction { tool, input },
            };
        }

        Self::Answer(content)
    }
}

#[derive(Deserialize)]
struct LlmResponseBody {
    tool: Option<String>,
    input: Option<String>,
    answer: Option<String>,
}

#[async_trait::async_trait]
pub trait Llm {
    async fn chat(&self, request: LlmPromptRequest) -> Result<LlmPromptResponse, LlmError>;
}
