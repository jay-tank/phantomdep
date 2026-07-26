//! Registry existence checks. The trait keeps the core testable with a mock;
//! `HttpRegistry` is the thin real adapter (PyPI / npm).

use crate::Ecosystem;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Existence {
    Exists,
    Missing,
    Unknown, // network error / offline
}

pub trait Registry {
    fn exists(&self, eco: Ecosystem, name: &str) -> Existence;
}

/// Real registry check over HTTPS.
pub struct HttpRegistry {
    agent: ureq::Agent,
}

impl HttpRegistry {
    pub fn new() -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(10))
            .user_agent("phantomdep (+https://github.com/jay-tank/phantomdep)")
            .build();
        HttpRegistry { agent }
    }

    fn url(eco: Ecosystem, name: &str) -> String {
        let n = urlencode(name);
        match eco {
            Ecosystem::PyPI => format!("https://pypi.org/pypi/{n}/json"),
            Ecosystem::Npm => format!("https://registry.npmjs.org/{n}"),
        }
    }
}

impl Default for HttpRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl Registry for HttpRegistry {
    fn exists(&self, eco: Ecosystem, name: &str) -> Existence {
        match self.agent.get(&HttpRegistry::url(eco, name)).call() {
            Ok(_) => Existence::Exists,
            Err(ureq::Error::Status(404, _)) => Existence::Missing,
            Err(ureq::Error::Status(_, _)) => Existence::Unknown,
            Err(_) => Existence::Unknown,
        }
    }
}

/// Minimal percent-encoding for the package-name path segment.
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'/' | b'@' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// Offline registry: everything is Unknown (used with --offline).
pub struct OfflineRegistry;
impl Registry for OfflineRegistry {
    fn exists(&self, _eco: Ecosystem, _name: &str) -> Existence {
        Existence::Unknown
    }
}

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::collections::HashSet;

    /// Test registry: names inserted "exist", everything else is Missing.
    pub struct MockRegistry {
        existing: HashSet<String>,
    }
    impl MockRegistry {
        pub fn with(names: &[&str]) -> Self {
            MockRegistry {
                existing: names.iter().map(|s| s.to_string()).collect(),
            }
        }
    }
    impl Registry for MockRegistry {
        fn exists(&self, _eco: Ecosystem, name: &str) -> Existence {
            if self.existing.contains(name) {
                Existence::Exists
            } else {
                Existence::Missing
            }
        }
    }

    #[test]
    fn url_shapes() {
        assert_eq!(
            HttpRegistry::url(Ecosystem::PyPI, "requests"),
            "https://pypi.org/pypi/requests/json"
        );
        assert_eq!(
            HttpRegistry::url(Ecosystem::Npm, "react"),
            "https://registry.npmjs.org/react"
        );
    }
}
