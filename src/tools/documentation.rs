// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use super::{ApprovedAction, Tool, ToolKind};

pub trait Documentation: Send + Sync {
    fn search(&self, query: &str) -> String;
}

pub struct MarkdownDocumentation;

impl Documentation for MarkdownDocumentation {
    fn search(&self, query: &str) -> String {
        let documents = [
            include_str!("../../knowledge_base/reset_password.md"),
            include_str!("../../knowledge_base/delete_account.md"),
            include_str!("../../knowledge_base/export_data.md"),
        ];
        let query = query.to_lowercase();
        let words = query
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| word.len() >= 4)
            .collect::<Vec<_>>();
        let matches = documents
            .into_iter()
            .filter(|document| {
                let document = document.to_lowercase();
                words.iter().any(|word| document.contains(word))
            })
            .collect::<Vec<_>>();

        if matches.is_empty() {
            "No matching documentation was found.".to_owned()
        } else {
            matches.join("\n\n---\n\n")
        }
    }
}

pub struct SearchDocumentation {
    documentation: Arc<dyn Documentation>,
}

impl SearchDocumentation {
    pub fn new(documentation: Arc<dyn Documentation>) -> Self {
        Self { documentation }
    }
}

impl Tool for SearchDocumentation {
    fn name(&self) -> ToolKind {
        ToolKind::SearchDocumentation
    }

    fn validate(&self, input: &str) -> Result<Arc<dyn ApprovedAction>, String> {
        if input
            .split(|character: char| !character.is_alphanumeric())
            .any(|word| word.len() >= 4)
        {
            Ok(Arc::new(SearchDocumentationAction {
                documentation: Arc::clone(&self.documentation),
                query: input.to_owned(),
            }))
        } else {
            Err("include at least one word with four letters".to_owned())
        }
    }
}

struct SearchDocumentationAction {
    documentation: Arc<dyn Documentation>,
    query: String,
}

impl ApprovedAction for SearchDocumentationAction {
    fn execute(&self) -> String {
        self.documentation.search(&self.query)
    }
}
