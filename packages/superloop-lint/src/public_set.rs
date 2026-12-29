//! Publication classification applies only to repositories declaring a manifest.

use std::path::Path;

use crate::finding::{Finding, Location};
use superloop_publication_profile::{Manifest, Selection, tracked_paths};

pub fn check(root: &Path, corpus: &crate::plan::CorpusPlan) -> (Option<Selection>, Vec<Finding>) {
    let name = Path::new("public-set.toml");
    let path = root.join(name);
    match path.symlink_metadata() {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return (
                None,
                vec![classified(
                    "manifest must be a regular file".into(),
                    Some(superloop_publication_profile::SelectionProblem::NotFile),
                )],
            );
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (
                None,
                corpus.missing_indexed_member(name).into_iter().collect(),
            );
        }
        Err(error) => return (None, vec![finding(error.to_string())]),
    }
    let text = match crate::observation::destination::read_text(root, &path) {
        Ok(text) => text,
        Err(error) => return (None, vec![finding(error.to_string())]),
    };
    let result = Manifest::parse(&text)
        .and_then(|manifest| tracked_paths(root).map(|paths| manifest.select(&paths)));
    match result {
        Ok(selection) => {
            let findings = selection
                .issues
                .iter()
                .cloned()
                .zip(&selection.problems)
                .map(|(detail, reason)| classified(detail, Some(*reason)))
                .collect();
            (Some(selection), findings)
        }
        Err(error) => (None, vec![finding(error)]),
    }
}

fn finding(detail: String) -> Finding {
    classified(detail, None)
}

fn classified(
    detail: String,
    reason: Option<superloop_publication_profile::SelectionProblem>,
) -> Finding {
    Finding::PublicSet {
        reason,
        detail,
        location: Location::new("public-set.toml", "", 0),
    }
}
