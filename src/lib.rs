//! phantomdep — detect hallucinated ("phantom") dependencies and likely typosquats.
//!
//! The core (manifest parsing, typosquat distance, classification) is pure and
//! unit-tested against a mock registry, so tests need no network. The real
//! PyPI/npm existence check is a thin adapter in [`registry`].

pub mod manifest;
pub mod registry;
pub mod report;
pub mod scan;
pub mod typosquat;

/// A package registry / ecosystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ecosystem {
    PyPI,
    Npm,
}

impl Ecosystem {
    pub fn as_str(&self) -> &'static str {
        match self {
            Ecosystem::PyPI => "pypi",
            Ecosystem::Npm => "npm",
        }
    }
}

/// A single declared/imported dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dep {
    pub name: String,
    pub eco: Ecosystem,
    pub source: String, // where we found it, e.g. "requirements.txt"
}

/// The verdict for one dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    /// Not found in the registry — a likely AI hallucination / phantom package.
    Phantom,
    /// Exists, but is one edit away from a popular package (possible typosquat).
    Typosquat(String),
    /// Could not determine (offline or registry error).
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub dep: Dep,
    pub verdict: Verdict,
}
