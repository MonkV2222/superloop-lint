// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Audit Meson's explicit path lists against the tracked-exclusive corpus.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::observation::{Counter, FailureClass, add, refuse};
use crate::{BytePath, ExecutionPlan, Finding};

/// One actionable difference between Meson's graph and the checkout.
#[derive(Debug, Serialize)]
pub struct MesonCensusRefusal {
    pub code: &'static str,
    pub repair: crate::Repair,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Copy)]
enum Defect {
    InvalidRequiredList,
    InvalidRequiredPattern,
    UnmatchedRequiredPattern,
    MissingRequiredPath,
    DuplicateDeclaredPath,
    StaleDeclaredPath,
    DeclaredPatternOverlap,
    StaleExcludedPath,
    MissingPath,
    UntrackedPath,
    MissingTrackedPath,
    TraversalFailure,
    InvalidTrackedMode,
}

impl MesonCensusRefusal {
    fn new(defect: Defect, path: String, detail: Option<String>) -> Self {
        Self {
            code: match defect {
                Defect::InvalidRequiredList => "invalid_required_list",
                Defect::InvalidRequiredPattern => "invalid_required_pattern",
                Defect::UnmatchedRequiredPattern => "unmatched_required_pattern",
                Defect::MissingRequiredPath => "missing_required_path",
                Defect::DuplicateDeclaredPath => "duplicate_declared_path",
                Defect::StaleDeclaredPath => "stale_declared_path",
                Defect::DeclaredPatternOverlap => "declared_pattern_overlap",
                Defect::StaleExcludedPath => "stale_excluded_path",
                Defect::MissingPath => "missing_path",
                Defect::UntrackedPath => "untracked_path",
                Defect::MissingTrackedPath => "missing_tracked_path",
                Defect::TraversalFailure => "traversal_failure",
                Defect::InvalidTrackedMode => "invalid_tracked_mode",
            },
            path,
            detail,
            repair: Self::repair(defect),
        }
    }

    fn from_corpus(finding: &Finding) -> Option<Self> {
        match finding {
            Finding::UntrackedPath { path } => {
                Some(Self::new(Defect::UntrackedPath, path.clone(), None))
            }
            Finding::MissingTrackedPath { path } => {
                Some(Self::new(Defect::MissingTrackedPath, path.clone(), None))
            }
            Finding::TraversalFailure { path, message } => Some(Self::new(
                Defect::TraversalFailure,
                path.clone(),
                Some(message.clone()),
            )),
            _ => None,
        }
    }

    fn repair(defect: Defect) -> crate::Repair {
        match defect {
            Defect::InvalidRequiredList => crate::Repair::edit("Correct the required TOML list."),
            Defect::InvalidRequiredPattern => {
                crate::Repair::edit("Use a single * in the basename.")
            }
            Defect::UnmatchedRequiredPattern => crate::Repair::edit(
                "Match at least one tracked regular file present in the checkout.",
            ),
            Defect::MissingRequiredPath => crate::Repair::edit(
                "Restore the required tracked file or a tracked regular file under the required directory.",
            ),
            Defect::DuplicateDeclaredPath => {
                crate::Repair::edit("Remove the duplicate declaration.")
            }
            Defect::StaleDeclaredPath => {
                crate::Repair::edit("Track it with git add, or remove the declaration.")
            }
            Defect::DeclaredPatternOverlap => {
                crate::Repair::edit("Remove the explicit row already covered by the pattern.")
            }
            Defect::StaleExcludedPath => crate::Repair::edit("Remove the stale exclusion."),
            Defect::MissingPath => {
                crate::Repair::edit("Add it to the declared or the excluded list.")
            }
            Defect::UntrackedPath => crate::Repair::edit(
                "Track the intended input or move the stray file out of the checkout.",
            ),
            Defect::MissingTrackedPath => {
                crate::Repair::edit("Restore it, or stage the deletion with git rm.")
            }
            Defect::TraversalFailure => crate::Repair::edit("Fix the reported cause and retry."),
            Defect::InvalidTrackedMode => {
                crate::Repair::edit("Use a tracked regular file with mode 100644 or 100755.")
            }
        }
    }
}

impl fmt::Display for MesonCensusRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut diagnosis = format!("{}: {}", self.code, self.path);
        if let Some(detail) = &self.detail {
            use std::fmt::Write as _;
            write!(diagnosis, ": {detail}")?;
        }
        formatter.write_str(&self.repair.render(diagnosis))
    }
}

/// The graph audit's stable, machine-readable result.
#[derive(Debug, Serialize)]
pub struct MesonCensusReport {
    pub tracked: usize,
    pub declared: usize,
    pub excluded: usize,
    pub pattern_matched: usize,
    pub failures: usize,
    pub clean: bool,
    pub refusals: Vec<MesonCensusRefusal>,
}

fn refusal(defect: Defect, path: &BytePath, detail: Option<String>) -> MesonCensusRefusal {
    MesonCensusRefusal::new(defect, path.display(), detail)
}

fn read_paths(file: &Path) -> Result<Vec<BytePath>, String> {
    let contents =
        fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
    contents
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            BytePath::from_bytes(line.as_bytes().to_vec())
                .map_err(|error| format!("{}: {line}: {error}", file.display()))
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequiredList {
    #[serde(rename = "version")]
    _version: [u64; 3],
    paths: Vec<RequiredPath>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequiredPath {
    path: String,
    #[serde(rename = "purpose")]
    _purpose: String,
    required: bool,
    #[serde(rename = "template")]
    _template: bool,
}

fn read_required_list(file: &Path) -> Result<RequiredList, String> {
    let contents = fs::read_to_string(file).map_err(|error| error.to_string())?;
    toml::from_str(&contents).map_err(|error| error.to_string())
}

fn required_refusals(
    root: &Path,
    file: &Path,
    modes: &[(BytePath, String)],
) -> Vec<MesonCensusRefusal> {
    let list = match read_required_list(file) {
        Ok(list) => list,
        Err(detail) => {
            return vec![MesonCensusRefusal::new(
                Defect::InvalidRequiredList,
                file.display().to_string(),
                Some(detail),
            )];
        }
    };
    let regular: BTreeSet<_> = modes
        .iter()
        .filter(|(path, mode)| {
            (mode.as_str() == "100644" || mode.as_str() == "100755")
                && crate::pattern::native_path(path).is_some_and(|native| {
                    fs::symlink_metadata(root.join(native))
                        .is_ok_and(|metadata| metadata.file_type().is_file())
                })
        })
        .map(|(path, _)| path.as_bytes())
        .collect();
    let mut refusals = Vec::new();
    let mut inspected = 0u64;
    for row in list.paths.into_iter().filter(|row| row.required) {
        inspected = inspected.saturating_add(1);
        let path = row.path;
        if path.contains('*') {
            let basename = path.rsplit('/').next().unwrap_or(&path);
            if path.matches('*').count() != 1 || !basename.contains('*') {
                refusals.push(MesonCensusRefusal::new(
                    Defect::InvalidRequiredPattern,
                    path,
                    None,
                ));
                continue;
            }
            let mut parts = path.split('*');
            let prefix = parts.next().unwrap_or("");
            let suffix = parts.next().unwrap_or("");
            if !regular.iter().any(|file| {
                file.strip_prefix(prefix.as_bytes())
                    .and_then(|middle| middle.strip_suffix(suffix.as_bytes()))
                    .is_some_and(|middle| !middle.contains(&b'/'))
            }) {
                refusals.push(MesonCensusRefusal::new(
                    Defect::UnmatchedRequiredPattern,
                    path,
                    None,
                ));
            }
        } else if path.ends_with('/') {
            if !regular.iter().any(|file| file.starts_with(path.as_bytes())) {
                refusals.push(MesonCensusRefusal::new(
                    Defect::MissingRequiredPath,
                    path,
                    None,
                ));
            }
        } else if !regular.contains(path.as_bytes()) {
            refusals.push(MesonCensusRefusal::new(
                Defect::MissingRequiredPath,
                path,
                None,
            ));
        }
    }
    add(Counter::ItemsInspected, inspected);
    refusals
}

fn tracked_modes(root: &Path) -> Result<Vec<(BytePath, String)>, String> {
    let output = superloop_publication_profile::git(root)
        .args(["ls-files", "--stage", "-z"])
        .output()
        .map_err(|error| format!("git ls-files --stage: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files --stage: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|record| !record.is_empty())
        .map(|record| {
            let mut parts = record.splitn(2, |byte| *byte == b'\t');
            let metadata = parts
                .next()
                .ok_or_else(|| String::from("git ls-files --stage: malformed record"))?;
            let path = parts
                .next()
                .ok_or_else(|| String::from("git ls-files --stage: malformed record"))?;
            let mode = metadata
                .split(|byte| *byte == b' ')
                .next()
                .ok_or_else(|| String::from("git ls-files --stage: mode absent"))?;
            let mode = std::str::from_utf8(mode)
                .map_err(|error| format!("git ls-files --stage: {error}"))?;
            let path = BytePath::from_bytes(path.to_vec())
                .map_err(|error| format!("git ls-files --stage: {error}"))?;
            Ok((path, mode.to_owned()))
        })
        .collect()
}

/// Compare the declared graph with the tracked-exclusive universe and index modes.
///
/// # Errors
///
/// Returns an error when an input list, regex, or Git metadata cannot be read.
pub fn audit_meson_census(
    plan: &ExecutionPlan,
    declared_file: &Path,
    excluded_file: &Path,
    pattern: &str,
    required_file: Option<&Path>,
) -> Result<MesonCensusReport, String> {
    audit_meson_census_classified(plan, declared_file, excluded_file, pattern, required_file)
        .map_err(|(message, _class)| message)
}

/// Audit with the refusal class already determined by the census.
///
/// # Errors
/// Returns the original census error and its classification.
pub fn audit_meson_census_classified(
    plan: &ExecutionPlan,
    declared_file: &Path,
    excluded_file: &Path,
    pattern: &str,
    required_file: Option<&Path>,
) -> Result<MesonCensusReport, (String, FailureClass)> {
    let span = crate::observation_span!("census.audit");
    let _stage = span.enter();
    let mut failure_class = FailureClass::Configuration;
    let result = (|| {
        let declared = read_paths(declared_file)?;
        let excluded = read_paths(excluded_file)?;
        let pattern = Regex::new(pattern).map_err(|error| {
            failure_class = FailureClass::Usage;
            error.to_string()
        })?;
        let corpus = plan.topology().corpus();
        let tracked: BTreeSet<_> = corpus.base().iter().cloned().collect();
        let mut refusals = Vec::new();
        let mut declared_set = BTreeSet::new();
        let excluded_set: BTreeSet<_> = excluded.iter().cloned().collect();

        for path in &declared {
            if !declared_set.insert(path.clone()) {
                refusals.push(refusal(Defect::DuplicateDeclaredPath, path, None));
            }
            if !tracked.contains(path) {
                refusals.push(refusal(Defect::StaleDeclaredPath, path, None));
            }
            if pattern.is_match(&path.display()) {
                refusals.push(refusal(Defect::DeclaredPatternOverlap, path, None));
            }
        }
        add(
            Counter::ItemsInspected,
            u64::try_from(declared.len()).unwrap_or(u64::MAX),
        );
        for path in &excluded_set {
            if !tracked.contains(path) {
                refusals.push(refusal(Defect::StaleExcludedPath, path, None));
            }
        }
        add(
            Counter::ItemsInspected,
            u64::try_from(excluded_set.len()).unwrap_or(u64::MAX),
        );

        let mut pattern_matched = 0;
        for path in &tracked {
            if pattern.is_match(&path.display()) {
                pattern_matched += 1;
            } else if !declared_set.contains(path) && !excluded_set.contains(path) {
                refusals.push(refusal(Defect::MissingPath, path, None));
            }
        }
        add(
            Counter::ItemsInspected,
            u64::try_from(tracked.len()).unwrap_or(u64::MAX),
        );

        let mut findings_inspected = 0u64;
        for finding in corpus.findings() {
            findings_inspected = findings_inspected.saturating_add(1);
            refusals.extend(MesonCensusRefusal::from_corpus(finding));
        }
        add(Counter::ItemsInspected, findings_inspected);

        let modes = tracked_modes(plan.root())?;
        for (path, mode) in &modes {
            if mode.as_str() != "100644" && mode.as_str() != "100755" {
                refusals.push(refusal(
                    Defect::InvalidTrackedMode,
                    path,
                    Some(mode.clone()),
                ));
            }
        }
        add(
            Counter::ItemsInspected,
            u64::try_from(modes.len()).unwrap_or(u64::MAX),
        );

        if let Some(file) = required_file {
            refusals.extend(required_refusals(plan.root(), file, &modes));
        }

        refusals.sort_by(|left, right| (&left.path, left.code).cmp(&(&right.path, right.code)));
        let failures = refusals.len();
        Ok(MesonCensusReport {
            tracked: tracked.len(),
            declared: declared.len(),
            excluded: excluded.len(),
            pattern_matched,
            failures,
            clean: failures == 0,
            refusals,
        })
    })();
    if result.is_err() {
        refuse(&span, failure_class);
    }
    result.map_err(|message| (message, failure_class))
}
