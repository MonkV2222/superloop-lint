//! Publication classification applies only to repositories declaring a manifest.

use std::path::Path;

use crate::finding::{Finding, Location};
use superloop_publication_profile::{Manifest, Selection, tracked_paths};

pub fn check(root: &Path, corpus: &crate::plan::CorpusPlan) -> (Option<Selection>, Vec<Finding>) {
    let mut paths = Vec::new();
    select(root, Some(corpus), &mut paths)
}

fn select(
    root: &Path,
    corpus: Option<&crate::plan::CorpusPlan>,
    paths: &mut Vec<String>,
) -> (Option<Selection>, Vec<Finding>) {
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
                corpus.map_or_else(
                    || {
                        vec![Finding::MissingTrackedPath {
                            path: "public-set.toml".into(),
                        }]
                    },
                    |plan| plan.missing_indexed_member(name).into_iter().collect(),
                ),
            );
        }
        Err(error) => return (None, vec![finding(error.to_string())]),
    }
    let text = match crate::observation::destination::read_text(root, &path) {
        Ok(text) => text,
        Err(error) => return (None, vec![finding(error.to_string())]),
    };
    let result = Manifest::parse(&text).and_then(|manifest| {
        if corpus.is_some() {
            *paths = tracked_paths(root)?;
        }
        Ok(manifest.select(paths))
    });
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

/// Write the chosen class only after every tracked name passes selection.
///
/// # Errors
/// Returns a refusal if Git, the manifest or the destination is unavailable.
pub fn write_public_set(
    root: &Path,
    included: bool,
    out: &Path,
) -> Result<(usize, Vec<Finding>), String> {
    let mut paths = match tracked_paths(root) {
        Ok(paths) => paths,
        Err(error) if error == "non-UTF-8 tracked path" => {
            return Ok((
                0,
                vec![finding(
                    "A tracked path is not valid UTF-8. Rename it.".into(),
                )],
            ));
        }
        Err(error) => {
            return Err(format!(
                "Git could not list the tracked paths. Check --root and run git status there to see why. {error}"
            ));
        }
    };
    if root
        .join("public-set.toml")
        .symlink_metadata()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        && !paths.iter().any(|path| path == "public-set.toml")
    {
        return Err("No public-set.toml at the repository root. Run in the repository root or pass --root DIR.".into());
    }
    let (selection, findings) = select(root, None, &mut paths);
    let Some(mut selection) = selection.filter(|_| findings.is_empty()) else {
        return Ok((0, findings));
    };
    selection.included.sort();
    paths.retain(|path| selection.included.binary_search(path).is_ok() == included);
    let mut bytes = Vec::new();
    for path in &paths {
        bytes.extend_from_slice(path.as_bytes());
        bytes.push(b'\n');
    }
    let _stage = crate::observation_span!("public-set.write").entered();
    // Resolve parent aliases but leave the last component for the writer to inspect.
    let folder = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if let (Ok(folder), Some(name)) = (folder.canonicalize(), out.file_name())
        && superloop_publication_profile::git(root)
            .args(["--literal-pathspecs", "ls-files", "--error-unmatch", "--"])
            .arg(folder.join(name))
            .output()
            .map_err(|error| format!("Git could not check {}. {error}", out.display()))?
            .status
            .success()
    {
        return Err(format!(
            "{}: Git tracks this file. Choose a path that Git does not track.",
            out.display()
        ));
    }
    crate::observation::destination::replace_register(out, &bytes)?;
    Ok((paths.len(), findings))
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
