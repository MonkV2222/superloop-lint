// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! One prose source from the paths selected by the label plan.

use std::path::{Path, PathBuf};

/// A project-relative path and its decoded Markdown.
#[derive(Debug, Clone)]
pub struct Source {
    path: PathBuf,
    text: String,
}

impl Source {
    /// Build a source from a path and its text.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, text: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            text: text.into(),
        }
    }

    /// The source's path, as the carrier reported it.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The source's text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}
