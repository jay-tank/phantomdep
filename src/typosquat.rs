//! Typosquat heuristic: is a name one small edit from a well-known package? (pure)

use crate::Ecosystem;

// Curated popular names. Not exhaustive — enough to catch the common conflation/typo
// targets that AI hallucinations and squatters gravitate to.
const POPULAR_PYPI: &[&str] = &[
    "requests",
    "numpy",
    "pandas",
    "flask",
    "django",
    "fastapi",
    "pydantic",
    "boto3",
    "scipy",
    "matplotlib",
    "pillow",
    "sqlalchemy",
    "pytest",
    "click",
    "rich",
    "httpx",
    "aiohttp",
    "beautifulsoup4",
    "scikit-learn",
    "tensorflow",
    "torch",
    "transformers",
    "openai",
    "anthropic",
    "redis",
    "celery",
    "uvicorn",
    "gunicorn",
    "poetry",
    "setuptools",
];
const POPULAR_NPM: &[&str] = &[
    "react",
    "react-dom",
    "express",
    "lodash",
    "axios",
    "next",
    "vue",
    "typescript",
    "webpack",
    "vite",
    "eslint",
    "prettier",
    "jest",
    "vitest",
    "chalk",
    "commander",
    "dotenv",
    "zod",
    "prisma",
    "tailwindcss",
    "redux",
    "moment",
    "dayjs",
    "uuid",
    "cors",
    "jsonwebtoken",
    "bcrypt",
    "mongoose",
    "socket.io",
    "nodemon",
];

fn popular_for(eco: Ecosystem) -> &'static [&'static str] {
    match eco {
        Ecosystem::PyPI => POPULAR_PYPI,
        Ecosystem::Npm => POPULAR_NPM,
    }
}

/// Levenshtein edit distance (iterative, two-row).
pub fn levenshtein(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

/// If `name` is exactly one edit from a popular package (and not equal to it),
/// return that popular name — a possible typosquat.
pub fn nearest_popular(name: &str, eco: Ecosystem) -> Option<String> {
    let lname = name.to_lowercase();
    for &pop in popular_for(eco) {
        if lname != pop && levenshtein(&lname, pop) == 1 {
            return Some(pop.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levenshtein_basics() {
        assert_eq!(levenshtein("kitten", "kitten"), 0);
        assert_eq!(levenshtein("reqests", "requests"), 1);
        assert_eq!(levenshtein("abc", "xyz"), 3);
    }

    #[test]
    fn catches_one_edit_typosquat() {
        assert_eq!(
            nearest_popular("reqests", Ecosystem::PyPI).as_deref(),
            Some("requests")
        );
        assert_eq!(
            nearest_popular("expres", Ecosystem::Npm).as_deref(),
            Some("express")
        );
    }

    #[test]
    fn exact_popular_is_not_flagged() {
        assert_eq!(nearest_popular("requests", Ecosystem::PyPI), None);
        assert_eq!(nearest_popular("react", Ecosystem::Npm), None);
    }

    #[test]
    fn distant_name_is_not_flagged() {
        assert_eq!(nearest_popular("my-internal-lib", Ecosystem::Npm), None);
    }
}
