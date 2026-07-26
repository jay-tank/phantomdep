//! Walk a directory for manifests and classify each dependency (core logic).

use crate::manifest;
use crate::registry::{Existence, Registry};
use crate::typosquat::nearest_popular;
use crate::{Dep, Finding, Verdict};
use std::fs;
use std::path::Path;

const SKIP_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    ".venv",
    "venv",
    "dist",
    "build",
    "target",
];
const MAX_FILE_BYTES: u64 = 2_000_000;

/// Collect deps from all supported manifests under `root` (file or directory).
pub fn collect_deps(root: &Path) -> Vec<Dep> {
    let mut deps = Vec::new();
    collect_recursive(root, &mut deps);
    manifest::dedup(deps)
}

fn collect_recursive(path: &Path, out: &mut Vec<Dep>) {
    if path.is_file() {
        if let Ok(meta) = path.metadata() {
            if meta.len() > MAX_FILE_BYTES {
                return;
            }
        }
        if let Ok(text) = fs::read_to_string(path) {
            if let Some(mut deps) = manifest::parse_file(path, &text) {
                out.append(&mut deps);
            }
        }
        return;
    }
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let skip = p
                .file_name()
                .map(|n| SKIP_DIRS.contains(&n.to_string_lossy().as_ref()))
                .unwrap_or(false);
            if !skip {
                collect_recursive(&p, out);
            }
        } else {
            collect_recursive(&p, out);
        }
    }
}

/// Classify each dep: Phantom (missing), Typosquat (exists but near-popular),
/// Unknown (offline/error), or Ok.
pub fn classify(deps: &[Dep], reg: &dyn Registry) -> Vec<Finding> {
    deps.iter()
        .map(|dep| {
            let verdict = match reg.exists(dep.eco, &dep.name) {
                Existence::Missing => Verdict::Phantom,
                Existence::Exists => match nearest_popular(&dep.name, dep.eco) {
                    Some(pop) => Verdict::Typosquat(pop),
                    None => Verdict::Ok,
                },
                Existence::Unknown => match nearest_popular(&dep.name, dep.eco) {
                    // offline: we can still surface a typosquat suspicion
                    Some(pop) => Verdict::Typosquat(pop),
                    None => Verdict::Unknown,
                },
            };
            Finding {
                dep: dep.clone(),
                verdict,
            }
        })
        .collect()
}

/// True if any finding is actionable (phantom or typosquat).
pub fn has_risk(findings: &[Finding]) -> bool {
    findings
        .iter()
        .any(|f| matches!(f.verdict, Verdict::Phantom | Verdict::Typosquat(_)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::mock::MockRegistry;
    use crate::Ecosystem;

    fn dep(name: &str, eco: Ecosystem) -> Dep {
        Dep {
            name: name.into(),
            eco,
            source: "test".into(),
        }
    }

    #[test]
    fn missing_package_is_phantom() {
        let reg = MockRegistry::with(&["requests"]);
        let deps = vec![dep("reqzuests-ai-helper", Ecosystem::PyPI)];
        let f = classify(&deps, &reg);
        assert_eq!(f[0].verdict, Verdict::Phantom);
        assert!(has_risk(&f));
    }

    #[test]
    fn existing_normal_package_is_ok() {
        let reg = MockRegistry::with(&["my-internal-lib"]);
        let f = classify(&[dep("my-internal-lib", Ecosystem::Npm)], &reg);
        assert_eq!(f[0].verdict, Verdict::Ok);
        assert!(!has_risk(&f));
    }

    #[test]
    fn existing_but_near_popular_is_typosquat() {
        // "reqests" exists in this mock registry but is 1 edit from "requests"
        let reg = MockRegistry::with(&["reqests"]);
        let f = classify(&[dep("reqests", Ecosystem::PyPI)], &reg);
        assert_eq!(f[0].verdict, Verdict::Typosquat("requests".into()));
    }
}
