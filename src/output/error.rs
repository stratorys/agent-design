// agent-design
//
// Copyright: 2026, Lucas Jahier - Stratorys
// License: Mozilla Public License v2.0 (MPL v2.0)
// SPDX-License-Identifier: MPL-2.0

#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("Failed to write output")]
    Write(#[from] std::io::Error),
}
