//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`citation_sites_and_formatter_repairs_reach_the_terminal`] | checkeroutput | Citation sites and formatter edits reach a terminal as JSON followed by the outcome. A control byte in a name stays escaped. |
//! | [`export_reports_success_at_the_terminal`] | checkeroutput | Export publishes the register and reports the outcome at a terminal. |

use std::process::{Command, Stdio};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(std::path::Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

#[cfg(unix)]
fn terminal(args: &[&str]) -> serde_json::Value {
    use std::io::Read;
    let width = nix::pty::Winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let pty = nix::pty::openpty(Some(&width), None).expect("pseudo-terminal");
    let mut master = std::fs::File::from(pty.master);
    let drain = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut buffer = [0; 4096];
        loop {
            match master.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => bytes.extend_from_slice(&buffer[..n]),
                Err(error) if error.raw_os_error() == Some(nix::libc::EIO) => break,
                Err(error) => panic!("terminal: {error}"),
            }
        }
        bytes
    });
    let mut command = Command::new(env!("CARGO_BIN_EXE_superloop-lint"));
    command.args(args);
    if args[0] != "fmt" {
        command.arg("--root").arg(root());
    }
    let outcome = command
        .stdout(Stdio::from(pty.slave))
        .output()
        .expect("command");
    drop(command);
    let bytes = drain.join().expect("drain");
    assert!(
        outcome.status.success(),
        "{}",
        String::from_utf8_lossy(&outcome.stderr)
    );
    let object: serde_json::Value = serde_json::from_slice(&bytes).expect("result");
    assert!(object.is_object());
    assert!(
        !bytes
            .iter()
            .chain(&outcome.stderr)
            .any(|byte| matches!(byte, 7 | 27))
    );
    let records: Vec<serde_json::Value> = serde_json::Deserializer::from_slice(&outcome.stderr)
        .into_iter()
        .map(|line| line.expect("diagnostic"))
        .collect();
    let last = records.last().expect("observation");
    let message = format!("{} completed. Exit 0.", args[0]);
    assert_eq!(last["message"], message);
    assert!(
        String::from_utf8_lossy(&outcome.stderr)
            .trim_end()
            .ends_with(&format!("\"{message}\"}}"))
    );
    object
}

/// Citation sites and formatter edits reach a terminal as JSON followed by the outcome. A control byte in a name stays escaped.
///
/// ´claim:checkeroutput:citation-sites-and-formatter-repairs-reach-the-terminal´
/// ´test:integration:citation-sites-and-formatter-repairs-reach-the-terminal´
#[cfg(unix)]
#[test]
fn citation_sites_and_formatter_repairs_reach_the_terminal() {
    terminal(&["citation-sites"]);
    let dir = tempfile::tempdir().expect("directory");
    let file = dir.path().join("note\x1b\x07.md");
    std::fs::write(&file, "Text.   \n").expect("source");
    let report = terminal(&["fmt", "--", file.to_str().expect("path")]);
    assert_eq!(
        report["changed"][0]["path"],
        file.to_str().expect("name"),
        "{report}"
    );
    assert_eq!(report["files_changed"], 1, "{report}");
    assert_eq!(std::fs::read_to_string(file).expect("edit"), "Text.\n");
}

/// Export publishes the register and reports the outcome at a terminal.
///
/// ´claim:checkeroutput:export-reports-success-at-the-terminal´
/// ´test:integration:export-reports-success-at-the-terminal´
#[cfg(unix)]
#[test]
fn export_reports_success_at_the_terminal() {
    let dir = tempfile::tempdir().expect("temporary export");
    let destination = dir.path().join("registry.toml");
    terminal(&[
        "export",
        "--owner",
        "SUPERLOOPLINT",
        "--out",
        destination.to_str().expect("path"),
    ]);
    assert!(destination.exists());
}
