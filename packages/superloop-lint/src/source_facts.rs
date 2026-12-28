// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Current-input Rust facts shared by the planned readers in one evaluation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::census::{TestFunction, scan_parsed_source};
use crate::constant::{ConstantDeclaration, scan_parsed_constants};
use crate::plan::ProfileSource;

type Key = (PathBuf, String);

struct Record {
    text: Arc<str>,
    macros: crate::census::MacroCounts,
    parse_error: Option<String>,
    tests: Option<Result<Vec<TestFunction>, String>>,
    constants: Option<Vec<ConstantDeclaration>>,
}

#[derive(Default)]
pub struct SourceFacts {
    tests: BTreeSet<Key>,
    constants: BTreeSet<Key>,
    pub(crate) workers: usize,
    records: BTreeMap<Key, Record>,
    #[cfg(test)]
    parses: usize,
}

impl SourceFacts {
    pub(crate) fn new(tests: &[ProfileSource], constants: &[ProfileSource]) -> Self {
        Self {
            tests: tests.iter().map(key).collect(),
            constants: constants.iter().map(key).collect(),
            ..Self::default()
        }
    }

    fn prepare(&mut self, package: &str, path: &Path, text: &str) -> &Record {
        let key = (path.to_path_buf(), package.to_owned());
        let stale = self
            .records
            .get(&key)
            .is_none_or(|record| record.text.as_ref() != text);
        if stale {
            let record = self.parse_record(&key, text, false);
            self.install(key.clone(), record);
        }
        &self.records[&key]
    }

    fn parse_record(&self, key: &Key, text: &str, batch: bool) -> Record {
        let (path, package) = key;
        let parsed = if batch {
            syn::parse_file(text)
        } else {
            let _stage = crate::observation_span!("reader.rust").entered();
            let result = syn::parse_file(text);
            count_parses(1, u64::from(result.is_err()));
            result
        };
        let mut macros = crate::census::MacroCounts::default();
        match parsed {
            Ok(file) => Record {
                text: Arc::from(text),
                parse_error: None,
                tests: self.tests.contains(key).then(|| {
                    scan_parsed_source(package, path, text, &file, batch.then_some(&mut macros))
                }),
                macros,
                constants: self
                    .constants
                    .contains(key)
                    .then(|| scan_parsed_constants(package, path, text, &file)),
            },
            Err(error) => Record {
                macros,
                text: Arc::from(text),
                parse_error: Some(error.to_string()),
                tests: None,
                constants: None,
            },
        }
    }

    fn install(&mut self, key: Key, record: Record) {
        #[cfg(test)]
        {
            self.parses += 1;
        }
        if record.macros.attempts != 0 {
            count_parses(record.macros.attempts, record.macros.failures);
        }
        self.records.insert(key, record);
    }

    /// Keep the normal serial read for Python, small plans, repeated keys
    /// and rechecks. A cache entry alone never proves that a read succeeded.
    pub(crate) fn inputs<'a>(
        &mut self,
        root: &'a Path,
        sources: &'a [ProfileSource],
    ) -> impl Iterator<Item = std::io::Result<Arc<str>>> + 'a {
        let mut prepared = BTreeMap::new();
        if self.workers > 1 {
            let rust = sources
                .iter()
                .enumerate()
                .filter(|(_, source)| !crate::python::is_python(source.path()))
                .collect::<Vec<_>>();
            let mut keys = BTreeSet::new();
            // Below 32 files, thread startup can cost more than the parsing it saves.
            if rust.len() >= 32
                && rust.iter().all(|(_, source)| keys.insert(key(source)))
                && keys.iter().any(|key| !self.records.contains_key(key))
            {
                let _stage = crate::observation_span!("reader.rust.batch").entered();
                // Limit each join to 128 inputs so temporary extraction results stay bounded.
                for chunk in rust.chunks(128) {
                    let results = distribute(chunk, self.workers, |&(_, source)| {
                        let text = crate::observation::destination::read_text(
                            root,
                            &root.join(source.path()),
                        )?;
                        let key = key(source);
                        if let Some(record) = self.records.get(&key)
                            && record.text.as_ref() == text
                        {
                            return Ok((Arc::clone(&record.text), None));
                        }
                        let record = self.parse_record(&key, &text, true);

                        Ok((Arc::clone(&record.text), Some(record)))
                    });
                    for (&(index, source), result) in chunk.iter().zip(results) {
                        let read = result.map(|(text, record)| {
                            if let Some(record) = record {
                                count_parses(1, u64::from(record.parse_error.is_some()));
                                self.install(key(source), record);
                            }
                            text
                        });
                        prepared.insert(index, read);
                    }
                }
            }
        }

        sources.iter().enumerate().map(move |(index, source)| {
            prepared.remove(&index).unwrap_or_else(|| {
                crate::observation::destination::read_text(root, &root.join(source.path()))
                    .map(Arc::from)
            })
        })
    }

    pub(crate) fn tests(
        &mut self,
        package: &str,
        path: &Path,
        text: &str,
    ) -> Result<Vec<TestFunction>, String> {
        if crate::python::is_python(path) {
            return crate::census::scan_source(package, path, text);
        }
        let record = self.prepare(package, path, text);
        if let Some(error) = &record.parse_error {
            return Err(error.clone());
        }
        record.tests.clone().unwrap_or_else(|| {
            #[cfg(test)]
            {
                self.parses += 1;
            }
            crate::census::scan_source(package, path, text)
        })
    }

    pub(crate) fn constants(
        &mut self,
        package: &str,
        path: &Path,
        text: &str,
    ) -> Result<Vec<ConstantDeclaration>, String> {
        let record = self.prepare(package, path, text);
        if let Some(error) = &record.parse_error {
            return Err(error.clone());
        }
        record.constants.clone().map_or_else(
            || {
                #[cfg(test)]
                {
                    self.parses += 1;
                }
                crate::constant::scan_constants(package, path, text)
            },
            Ok,
        )
    }

    #[cfg(test)]
    pub(crate) const fn parse_count(&self) -> usize {
        self.parses
    }
}

fn key(source: &ProfileSource) -> Key {
    (source.path().to_path_buf(), source.package().to_owned())
}

/// Each worker owns its results until joining. A failed spawn leaves the
/// same cursor for the caller. A panic unwinds the scope before publication.
fn distribute<T: Sync, R: Send>(
    items: &[T],
    workers: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let drain = || {
        let mut rows = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(index) else {
                return rows;
            };
            rows.push((index, work(item)));
        }
    };
    let mut rows = std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 1..workers {
            if let Ok(handle) = std::thread::Builder::new()
                .stack_size(8 * 1024 * 1024)
                .spawn_scoped(scope, drain)
            {
                handles.push(handle);
            }
        }
        let mut rows = drain();
        for handle in handles {
            match handle.join() {
                Ok(batch) => rows.extend(batch),
                Err(payload) => std::panic::resume_unwind(payload),
            }
        }

        rows
    });
    rows.sort_unstable_by_key(|(index, _)| *index);
    rows.into_iter().map(|(_, value)| value).collect()
}

fn count_parses(attempts: u64, failed: u64) {
    use crate::observation::{WorkCounter as Counter, add_work};
    add_work(Counter::ParseAttempts, attempts);
    add_work(Counter::ParseRustAttempts, attempts);
    add_work(Counter::ParseFailures, failed);
    add_work(Counter::ParseRustFailures, failed);
}
