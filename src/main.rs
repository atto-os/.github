//! attos-policy runner: lint one repo checkout, or a fleet of checkouts.
//!
//! Usage:
//!   attos-policy lint <repo-dir>
//!   attos-policy fleet <root-dir>   # one subdir per repo, under <root-dir>
//!
//! Exit codes: 0 = every receipt PASS, 1 = at least one FAIL,
//! 2 = usage / I/O error. Receipts print in rule-table order, one per
//! line, so CI logs are diff-stable. No external dependencies: the
//! filesystem walk below is std-only, keeping the build hermetic.

use attos_policy::{all_passed, lint, Manifest, Receipt};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!("usage: attos-policy lint <repo-dir> | attos-policy fleet <root-dir>");
    std::process::exit(2);
}

/// Read a file as UTF-8, treating a missing/unreadable file as empty.
/// A missing README is a policy FAIL (ReadmeNonEmpty), not a runner error.
fn read_or_empty(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// True when `dir` contains at least one `#[test]` in any `.rs` file
/// under `src/` or `tests/`, recursively.
fn has_tests(dir: &Path) -> bool {
    for sub in ["src", "tests"] {
        if any_test_file(&dir.join(sub)) {
            return true;
        }
    }
    false
}

fn any_test_file(dir: &Path) -> bool {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if any_test_file(&path) {
                return true;
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            if read_or_empty(&path).contains("#[test]") {
                return true;
            }
        }
    }
    false
}

/// Build the policy `Manifest` for one repo checkout directory.
fn manifest_for(dir: &Path) -> Manifest<'static> {
    // Leak the name so Manifest's borrowed lifetime outlives this call;
    // the runner is short-lived and this avoids threading lifetimes
    // through the fleet loop for no benefit.
    let name: &'static str = Box::leak(
        dir.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| dir.to_string_lossy().into_owned())
            .into_boxed_str(),
    );
    let readme: &'static str = Box::leak(read_or_empty(&dir.join("README.md")).into_boxed_str());
    Manifest {
        name,
        readme,
        has_crate: dir.join("Cargo.toml").is_file() && dir.join("src").is_dir(),
        has_tests: has_tests(dir),
    }
}

fn print_receipts(name: &str, receipts: &[Receipt]) {
    for r in receipts {
        println!("{name}: {} {}", r.rule, r.verdict);
    }
}

fn lint_dir(dir: &Path) -> Result<bool, String> {
    if !dir.is_dir() {
        return Err(format!("not a directory: {}", dir.display()));
    }
    // Canonicalize so `lint .` still reports the real directory name.
    let dir = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let receipts = lint(&manifest_for(&dir));
    print_receipts(
        dir.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .as_deref()
            .unwrap_or("?"),
        &receipts,
    );
    Ok(all_passed(&receipts))
}

fn fleet(root: &Path) -> Result<bool, String> {
    if !root.is_dir() {
        return Err(format!("not a directory: {}", root.display()));
    }
    let mut dirs: Vec<PathBuf> = fs::read_dir(root)
        .map_err(|e| format!("cannot read {}: {e}", root.display()))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    if dirs.is_empty() {
        return Err(format!("no repo subdirectories under {}", root.display()));
    }
    let mut all_ok = true;
    for dir in &dirs {
        match lint_dir(dir) {
            Ok(ok) => all_ok &= ok,
            Err(e) => {
                eprintln!("ERROR {e}");
                all_ok = false;
            }
        }
    }
    Ok(all_ok)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (mode, target) = match (args.next(), args.next()) {
        (Some(m), Some(t)) if args.next().is_none() => (m, PathBuf::from(t)),
        _ => usage(),
    };
    let result = match mode.as_str() {
        "lint" => lint_dir(&target),
        "fleet" => fleet(&target),
        _ => usage(),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("ERROR {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("attos-policy-{tag}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn lint_passes_for_complete_repo() {
        let dir = scratch("pass");
        fs::write(dir.join("README.md"), "# demo\n").unwrap();
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "#[test]\nfn t() {}\n").unwrap();
        assert!(lint_dir(&dir).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lint_fails_without_readme_and_tests() {
        let dir = scratch("fail");
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
        assert!(!lint_dir(&dir).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn fleet_reports_every_subdir() {
        let root = scratch("fleet");
        let good = root.join("good");
        fs::create_dir_all(good.join("src")).unwrap();
        fs::write(good.join("README.md"), "# good\n").unwrap();
        fs::write(good.join("Cargo.toml"), "[package]\nname = \"good\"\n").unwrap();
        fs::write(good.join("src/lib.rs"), "#[test]\nfn t() {}\n").unwrap();
        let bad = root.join("bad");
        fs::create_dir_all(bad.join("src")).unwrap();
        fs::write(bad.join("src/lib.rs"), "pub fn f() {}\n").unwrap();
        assert!(!fleet(&root).unwrap());
        let _ = fs::remove_dir_all(&root);
    }
}
