# Using phantomdep

Point it at a project; it finds the manifests and checks every dependency against the
real registry.

```bash
phantomdep                    # current directory (recursive)
phantomdep ./service          # a specific directory
phantomdep requirements.txt   # a single manifest
```

Directory scans skip `.git`, `node_modules`, `.venv`, `venv`, `dist`, `build`, `target`,
and ignore files over ~2 MB.

## What it checks

- **`requirements.txt`** → PyPI (name is taken up to the first `= < > ! ~ [ ; ` or space;
  `-r`/`-e`/`--flag` lines are skipped)
- **`package.json`** → npm (`dependencies`, `devDependencies`, `peerDependencies`,
  `optionalDependencies`)

Each dependency gets one verdict:

| Verdict | Meaning |
| :--- | :--- |
| **phantom** | Not in the registry — likely an AI hallucination. Don't install it. |
| **typosquat** | Exists, but one edit from a popular package. Confirm it's the one you meant. |
| **ok** | Exists, nothing suspicious. |
| **unknown** | Couldn't check (offline or a registry error). |

## Flags

- `--offline` — don't hit the network; only flag typosquat-shaped names (everything else
  becomes `unknown`). Useful in air-gapped CI or for a fast local pre-check.
- `--json` — machine-readable output (`{ checked, flagged, findings[] }`).
- `--no-color` — plain output.
- `--version`, `-h/--help`.

## Exit codes

- `0` — clean (or no manifests found)
- `1` — at least one phantom / typosquat dependency
- `2` — usage error

## As a CI / pre-commit gate

```yaml
# GitHub Actions
- run: |
    cargo install phantomdep
    phantomdep .
```

```bash
# .git/hooks/pre-commit
phantomdep --offline . || {
  echo "phantomdep flagged a suspicious dependency name. Run 'phantomdep .' for details."
  exit 1
}
```

(Use `--offline` in the hook for speed; run the full networked check in CI.)
