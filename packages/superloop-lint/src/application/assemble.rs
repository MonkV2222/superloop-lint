// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    AssembleReport, AssembledDocument, Assembly, AssemblyWritePlan, ExecutionPlan, Finding, Path,
    ReportedFinding, Severity, part_duplicate_mints, write_assembly,
};
use crate::observation::{FailureClass, StageDescriptor, StageMode, WorkCounter, add, refuse};

const STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("assemble.verify", StageMode::Verify)
        .with_counters(&[WorkCounter::ChecksRun, WorkCounter::ItemsInspected]),
    StageDescriptor::new("assemble.write", StageMode::Publish),
];

pub const VERIFY_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "assemble-verify",
    stages: STAGES,
};
pub const WRITE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "assemble-write",
    stages: STAGES,
};

pub fn assemble_with_plan(plan: &ExecutionPlan, write: bool) -> AssembleReport {
    assemble_with_write_plan(plan.assembly_write(), write)
}

pub fn assemble_with_write_plan(plan: AssemblyWritePlan<'_>, write: bool) -> AssembleReport {
    let root = plan.root();

    let mut assemblies = Vec::new();
    let mut findings = plan.guard().topology().corpus().listing_failures();
    let inventory_available = findings.is_empty();

    for run in plan.publications().runs() {
        if !inventory_available {
            break;
        }
        let assembly = run.assembly();
        let (assembled, mut assembly_findings) = {
            let _stage = crate::observation_span!("assemble.verify").entered();
            add(WorkCounter::ChecksRun, 1);
            add(WorkCounter::ItemsInspected, 1);
            crate::assembly::verify_in_corpus(
                root,
                assembly,
                Some(plan.guard().topology().corpus()),
            )
        };

        if !assembled.dormant {
            assembly_findings.extend(part_duplicate_mints(root, assembly, run.owner()));
        }

        let fresh =
            !assembled.draft && assembled.text.is_some() && !assembly_findings.iter().any(is_stale);

        if write && assembled.draft && assembled.text.is_some() {
            assembly_findings.push(Finding::DraftAssemblyWrite {
                target: crate::pattern::display_path(assembly.target()),
                parts: crate::pattern::display_path(assembly.parts()),
                manifest: crate::pattern::display_path(assembly.manifest()),
            });
        }

        let written =
            write && !assembled.draft && !fresh && assembly_findings.iter().all(is_stale) && {
                let stage = crate::observation_span!("assemble.write").entered();
                let (written, failed) = write_one(
                    root,
                    assembly,
                    assembled.text.as_deref(),
                    assembled.dormant,
                    &mut assembly_findings,
                );
                if failed {
                    refuse(&stage, FailureClass::Mutation);
                }
                written
            };

        assemblies.push(AssembledDocument {
            parts: crate::pattern::display_path(assembly.parts()),
            manifest: crate::pattern::display_path(assembly.manifest()),
            target: crate::pattern::display_path(assembly.target()),
            dormant: assembled.dormant,
            draft: assembled.draft,
            assembled: assembled.parts,
            bytes: assembled.text.as_ref().map(String::len),
            fresh,
            written,
        });

        findings.extend(assembly_findings);
    }

    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    let configuration_blocked = !write && !super::verify_write_guard(plan.guard()).1.is_empty();
    let edited_target = existing_target(&findings).map(str::to_owned);
    let reported: Vec<ReportedFinding> = findings
        .into_iter()
        .map(|finding| {
            let writable = !write && matches!(finding, Finding::StaleAssembly { .. });
            ReportedFinding::new(
                finding,
                false,
                &crate::repair::Context {
                    invocation: Some(crate::repair::Invocation {
                        root,
                        snapshot: plan.guard().snapshot(),
                    }),
                    writable,
                    edited_target: edited_target.as_deref(),
                    configuration_blocked,
                    ..Default::default()
                },
            )
        })
        .collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    AssembleReport {
        root: root.to_string_lossy().into_owned(),
        write,
        assemblies,
        failures,
        findings: reported,
    }
}

pub(super) fn existing_target(findings: &[Finding]) -> Option<&str> {
    findings.iter().find_map(|finding| match finding {
        Finding::StaleAssembly {
            absent: false,
            target,
            ..
        } => Some(target.as_str()),
        _ => None,
    })
}

const fn is_stale(finding: &Finding) -> bool {
    matches!(finding, Finding::StaleAssembly { .. })
}

pub(super) fn write_one(
    root: &Path,
    assembly: &Assembly,
    text: Option<&str>,
    dormant: bool,
    findings: &mut Vec<Finding>,
) -> (bool, bool) {
    let Some(text) = text else {
        return (false, !dormant);
    };

    match write_assembly(root, assembly, text) {
        Ok(()) => {
            findings.retain(|finding| !is_stale(finding));

            (true, false)
        }
        Err(message) => {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(assembly.target()),
                message,
            });

            (false, true)
        }
    }
}
