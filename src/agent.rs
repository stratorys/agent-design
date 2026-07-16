// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use crate::llm::{Llm, LlmError, LlmPrompt, LlmPromptRequest, LlmPromptResponse, LlmPromptRole};
use crate::tools::ToolRegistry;

const MAX_STEPS: usize = 3;

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error(transparent)]
    Llm(#[from] LlmError),
    #[error("Agent stopped after {MAX_STEPS} tool calls")]
    TooManyToolCalls,
}

pub struct Agent {
    llm: Arc<dyn Llm>,
    tools: ToolRegistry,
    prompts: Vec<LlmPrompt>,
}

impl Agent {
    pub fn new(llm: Arc<dyn Llm>, tools: ToolRegistry) -> Self {
        Self {
            llm,
            tools,
            prompts: vec![LlmPrompt::new(
                LlmPromptRole::System,
                "Reply only with one JSON object. To use search_documentation or \
                 get_account_status, reply with {\"tool\": \"tool name\", \"input\": \"tool \
                 input\"}. For a final answer, reply with {\"answer\": \"your answer\"}. Ask for \
                 an email address in the answer when get_account_status needs one."
                    .to_owned(),
            )],
        }
    }

    pub async fn ask(&mut self, question: String) -> Result<String, AgentError> {
        self.prompts
            .push(LlmPrompt::new(LlmPromptRole::User, question));

        for _ in 0..MAX_STEPS {
            let response = self
                .llm
                .chat(LlmPromptRequest::new(self.prompts.clone()))
                .await?;

            match response {
                LlmPromptResponse::Answer(answer) => {
                    self.prompts
                        .push(LlmPrompt::new(LlmPromptRole::Assistant, answer.clone()));
                    return Ok(answer);
                }
                LlmPromptResponse::Action { request, action } => {
                    let result = match self.tools.validate(action) {
                        Ok(action) => action.execute(),
                        Err(error) => format!("Tool blocked: {error}"),
                    };
                    self.prompts
                        .push(LlmPrompt::new(LlmPromptRole::Assistant, request));
                    self.prompts.push(LlmPrompt::new(
                        LlmPromptRole::User,
                        format!("Tool result:\n{result}\n\nNow answer the original question."),
                    ));
                }
            }
        }

        Err(AgentError::TooManyToolCalls)
    }
}
