// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

use std::sync::Arc;

use super::{ApprovedAction, Tool, ToolKind};

pub struct GetAccountStatus;

impl Tool for GetAccountStatus {
    fn name(&self) -> ToolKind {
        ToolKind::GetAccountStatus
    }

    fn validate(&self, email: &str) -> Result<Arc<dyn ApprovedAction>, String> {
        let Some((local, domain)) = email.trim().split_once('@') else {
            return Err("provide an email address".to_owned());
        };

        if local.is_empty() || domain.is_empty() || !domain.contains('.') {
            return Err("provide a valid email address".to_owned());
        }

        Ok(Arc::new(GetAccountStatusAction {
            email: email.trim().to_owned(),
        }))
    }
}

struct GetAccountStatusAction {
    email: String,
}

impl ApprovedAction for GetAccountStatusAction {
    fn execute(&self) -> String {
        format!("Account for {} is active.", self.email)
    }
}
