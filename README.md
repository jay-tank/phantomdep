# phantomdep

> Catch **phantom dependencies** before you install them — packages your code or manifests reference that **don't exist in the registry** (the "slopsquatting" trap AI assistants create), plus names that look like typosquats of popular packages.

[![CI](https://github.com/jay-tank/phantomdep/actions/workflows/ci.yml/badge.svg)](https://github.com/jay-tank/phantomdep/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

AI coding assistants have a well-documented habit: they confidently suggest packages that
**don't exist**. A 2025 USENIX study found ~1 in 5 AI-recommended packages were
hallucinated. Attackers noticed, and now pre-register those invented names — so a
copy-pasted `pip install` or `npm install` can pull a malicious package that was never
real. It even has a name now: **slopsquatting**.

`phantomdep` is a small, fast guard against exactly that. Point it at a project and it
checks every dependency against the real registry:

```text
$ phantomdep

⚠  2 phantom dependency(ies) — not found in the registry (likely hallucinated):
  ● super-ai-helper-9000 [pypi]  requirements.txt
  ● react-codeshift [npm]  package.json

⚠  1 possible typosquat(s) — one edit from a popular package:
  ● reqests ~ did you mean 'requests'?  requirements.txt
```

Exit code `1` when something's flagged, so it works as a **pre-commit or CI gate** — the
package gets blocked *before* it's ever installed.

## Why it exists (and why not just a chatbot)

The whole point is that it checks the **live registry** about **your** actual
dependencies — something a chat window can't do reliably (the chatbot is often the thing
that hallucinated the package in the first place). Existing supply-chain scanners
(Safety, dep-scan, Socket) focus on **known CVEs / malware** or are paid platforms;
phantomdep does one sharp, missing thing: **"does this package actually exist, and is it a
likely hallucination or typosquat?"** — as a free, single-binary CLI.

## Install

```bash
cargo install phantomdep
# or build from source:
git clone https://github.com/jay-tank/phantomdep.git && cd phantomdep && cargo build --release
```

A single static binary, nothing to run it against but your project.

## Use it

```bash
phantomdep                      # scan current directory
phantomdep ./path/to/project    # scan a specific path
phantomdep requirements.txt     # scan a single file
phantomdep --offline            # skip registry lookups; only flag typosquat-shaped names
phantomdep --json               # machine-readable output
```

It scans **`requirements.txt`** (PyPI) and **`package.json`** (npm) today — dependencies,
dev, peer, and optional. Each package is classified as:

- **phantom** — not found in the registry → likely hallucinated, do not install
- **typosquat** — exists, but one edit from a popular name → double-check it's the real one
- **ok** — exists and unremarkable
- **unknown** — couldn't check (offline / registry error)

## Honest scope

- **v0.1 covers PyPI + npm** (the ecosystems most hit by AI hallucination). Go modules,
  crates, and RubyGems are on the roadmap — each is just another parser + registry adapter.
- Registry checks are **sequential** in v0.1 (fine for typical manifests); concurrent
  lookups are an easy follow-up.
- The typosquat list is a curated set of popular packages, not exhaustive — it catches the
  common conflation/typo targets, not every possible squat.
- Existence ≠ safety: phantomdep tells you a package is *real*, not that it's *trustworthy*.
  Pair it with a CVE/malware scanner for full coverage.

## License

MIT — see [LICENSE](LICENSE).
