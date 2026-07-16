// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

mod agent;
mod input;
mod llm;
mod output;
mod providers;
mod tools;

use std::sync::Arc;

use crate::agent::Agent;
use crate::input::{TerminalInput, UserInput};
use crate::output::{AssistantOutput, FanoutOutput, TerminalOutput};
use crate::providers::gemma::Gemma;
use crate::tools::documentation::Documentation;
use crate::tools::{GetAccountStatus, MarkdownDocumentation, SearchDocumentation, ToolRegistry};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_owned());
    let model = std::env::var("MODEL_NAME").unwrap_or_else(|_| "gemma4-12b".to_owned());
    let client = Arc::new(Gemma::new(base_url, model));
    let documentation: Arc<dyn Documentation> = Arc::new(MarkdownDocumentation);
    let tools = ToolRegistry::new()
        .add_tool(SearchDocumentation::new(documentation))
        .add_tool(GetAccountStatus);
    let mut agent = Agent::new(client, tools);
    let input = TerminalInput::new();
    let output = FanoutOutput::new(vec![Arc::new(TerminalOutput)]);

    run(&mut agent, &input, &output).await;
}

async fn run<I: UserInput, O: AssistantOutput>(agent: &mut Agent, input: &I, output: &O) {
    loop {
        let question = match input.next_message().await {
            Ok(Some(question)) => question,
            Ok(None) => break,
            Err(error) => {
                eprintln!("Input error: {error}");
                break;
            }
        };

        if question == "exit" {
            break;
        }
        if question.is_empty() {
            continue;
        }

        match agent.ask(question).await {
            Ok(response) => {
                if let Err(error) = output.send(&response).await {
                    eprintln!("Output error: {error}");
                }
            }
            Err(error) => eprintln!("Agent error: {error}"),
        }
    }
}
