# Examples

Sample manifests with a mix of real, phantom, and typosquat dependencies.

```bash
# PyPI: requests/flask are real; reqests + super-ai-helper-9000 are flagged
phantomdep examples/requirements.txt

# npm: react/axios are real; react-codeshift (a known hallucination) is phantom,
#      expres is a typosquat of express
phantomdep examples/package.json

# scan both at once
phantomdep examples/

# offline (typosquat heuristic only)
phantomdep examples/ --offline
```

> `react-codeshift` is a real-world example: an AI-hallucinated mash-up of `jscodeshift`
> and `react-codemod` that was flagged in the wild in early 2026.
