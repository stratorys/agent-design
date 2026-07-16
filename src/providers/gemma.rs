// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::llm::{Llm, LlmError, LlmPrompt, LlmPromptRequest, LlmPromptResponse};

const REQUEST_TIMEOUT: Duration = Duration::from_mins(5);

pub struct Gemma {
    http: reqwest::Client,
    base_url: String,
    model: String,
}

impl Gemma {
    pub fn new(base_url: String, model: String) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url,
            model,
        }
    }
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<LlmPrompt>,
    response_format: Value,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

#[derive(Deserialize)]
struct ChatChoiceMessage {
    content: String,
}

#[async_trait::async_trait]
impl Llm for Gemma {
    async fn chat(&self, request: LlmPromptRequest) -> Result<LlmPromptResponse, LlmError> {
        let body = ChatRequest {
            model: self.model.clone(),
            messages: request.into_prompts(),
            response_format: json!({"type": "json_object"}),
        };

        let response = self
            .http
            .post(format!("{}/v1/chat/completions", self.base_url))
            .timeout(REQUEST_TIMEOUT)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json::<ChatResponse>()
            .await?;

        let choice = response
            .choices
            .into_iter()
            .next()
            .ok_or(LlmError::EmptyResponse)?;
        Ok(LlmPromptResponse::from_content(choice.message.content))
    }
}
