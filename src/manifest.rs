//! Parse dependency manifests into a normalized `Dep` list (pure).

use crate::{Dep, Ecosystem};
use std::path::Path;

/// Parse a `requirements.txt` body into PyPI deps.
pub fn parse_requirements(text: &str, source: &str) -> Vec<Dep> {
    let mut deps = Vec::new();
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line.starts_with('-') {
            continue; // skip flags like -r, -e, --hash lines
        }
        // name ends at the first version/extras/marker delimiter
        let end = line
            .find(|c: char| "=<>!~[; ".contains(c))
            .unwrap_or(line.len());
        let name = line[..end].trim();
        if !name.is_empty() {
            deps.push(Dep {
                name: name.to_string(),
                eco: Ecosystem::PyPI,
                source: source.to_string(),
            });
        }
    }
    deps
}

/// Parse a `package.json` body into npm deps (dependencies + devDependencies).
pub fn parse_package_json(text: &str, source: &str) -> Vec<Dep> {
    let mut deps = Vec::new();
    let val: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(_) => return deps,
    };
    for section in [
        "dependencies",
        "devDependencies",
        "peerDependencies",
        "optionalDependencies",
    ] {
        if let Some(obj) = val.get(section).and_then(|s| s.as_object()) {
            for name in obj.keys() {
                deps.push(Dep {
                    name: name.clone(),
                    eco: Ecosystem::Npm,
                    source: source.to_string(),
                });
            }
        }
    }
    deps
}

/// Dispatch on a file name; returns None for files we don't handle.
pub fn parse_file(path: &Path, text: &str) -> Option<Vec<Dep>> {
    let name = path.file_name()?.to_string_lossy();
    let src = path.to_string_lossy().to_string();
    if name == "requirements.txt" || name.starts_with("requirements") && name.ends_with(".txt") {
        Some(parse_requirements(text, &src))
    } else if name == "package.json" {
        Some(parse_package_json(text, &src))
    } else {
        None
    }
}

/// De-duplicate deps by (eco, name), keeping first-seen source.
pub fn dedup(mut deps: Vec<Dep>) -> Vec<Dep> {
    let mut seen = std::collections::HashSet::new();
    deps.retain(|d| seen.insert((d.eco, d.name.clone())));
    deps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requirements_extracts_names_ignoring_versions_and_comments() {
        let txt = "requests==2.31.0\n# a comment\nnumpy>=1.0\nflask[async]~=3.0  # inline\n-r other.txt\n\ndjango";
        let deps = parse_requirements(txt, "requirements.txt");
        let names: Vec<_> = deps.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, vec!["requests", "numpy", "flask", "django"]);
        assert!(deps.iter().all(|d| d.eco == Ecosystem::PyPI));
    }

    #[test]
    fn package_json_collects_deps_and_devdeps() {
        let txt =
            r#"{"dependencies":{"react":"^18","axios":"^1"},"devDependencies":{"jest":"^29"}}"#;
        let mut names: Vec<_> = parse_package_json(txt, "package.json")
            .iter()
            .map(|d| d.name.clone())
            .collect();
        names.sort();
        assert_eq!(names, vec!["axios", "jest", "react"]);
    }

    #[test]
    fn bad_json_yields_nothing() {
        assert!(parse_package_json("{not json", "package.json").is_empty());
    }

    #[test]
    fn dedup_removes_duplicates() {
        let d = |n: &str| Dep {
            name: n.into(),
            eco: Ecosystem::PyPI,
            source: "x".into(),
        };
        let out = dedup(vec![d("a"), d("a"), d("b")]);
        assert_eq!(out.len(), 2);
    }
}
