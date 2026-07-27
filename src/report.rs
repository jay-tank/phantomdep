//! Render findings to the terminal or as JSON.

use crate::{Finding, Verdict};

pub fn render_text(findings: &[Finding], color: bool) -> String {
    let paint = |s: &str, code: &str| {
        if color {
            format!("\x1b[{code}m{s}\x1b[0m")
        } else {
            s.to_string()
        }
    };

    let phantom: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.verdict == Verdict::Phantom)
        .collect();
    let squat: Vec<&Finding> = findings
        .iter()
        .filter(|f| matches!(f.verdict, Verdict::Typosquat(_)))
        .collect();
    let unknown = findings
        .iter()
        .filter(|f| f.verdict == Verdict::Unknown)
        .count();
    let ok = findings.iter().filter(|f| f.verdict == Verdict::Ok).count();

    let mut out = String::new();

    if phantom.is_empty() && squat.is_empty() {
        out.push_str(&format!(
            "\n{} {} dependencies checked — nothing phantom.\n\n",
            paint("✓", "32"),
            findings.len()
        ));
        return out;
    }

    if !phantom.is_empty() {
        out.push_str(&format!(
            "\n{}  {} phantom dependency(ies) — not found in the registry (likely hallucinated):\n",
            paint("⚠", "31;1"),
            phantom.len()
        ));
        for f in &phantom {
            out.push_str(&format!(
                "  {} {} {}  {}\n",
                paint("●", "31"),
                f.dep.name,
                paint(&format!("[{}]", f.dep.eco.as_str()), "90"),
                paint(&f.dep.source, "90"),
            ));
        }
    }

    if !squat.is_empty() {
        out.push_str(&format!(
            "\n{}  {} possible typosquat(s) — one edit from a popular package:\n",
            paint("⚠", "33;1"),
            squat.len()
        ));
        for f in &squat {
            if let Verdict::Typosquat(pop) = &f.verdict {
                out.push_str(&format!(
                    "  {} {} {} {}  {}\n",
                    paint("●", "33"),
                    f.dep.name,
                    paint("~", "90"),
                    paint(&format!("did you mean '{pop}'?"), "33"),
                    paint(&f.dep.source, "90"),
                ));
            }
        }
    }

    out.push_str(&format!(
        "\n{} ok · {} unknown · {} flagged\n\n",
        ok,
        unknown,
        phantom.len() + squat.len()
    ));
    out
}

pub fn to_json(findings: &[Finding]) -> String {
    let items: Vec<serde_json::Value> = findings
        .iter()
        .map(|f| {
            let (verdict, suggestion) = match &f.verdict {
                Verdict::Ok => ("ok", serde_json::Value::Null),
                Verdict::Phantom => ("phantom", serde_json::Value::Null),
                Verdict::Unknown => ("unknown", serde_json::Value::Null),
                Verdict::Typosquat(p) => ("typosquat", serde_json::Value::String(p.clone())),
            };
            serde_json::json!({
                "name": f.dep.name,
                "ecosystem": f.dep.eco.as_str(),
                "source": f.dep.source,
                "verdict": verdict,
                "suggestion": suggestion,
            })
        })
        .collect();
    let flagged = findings
        .iter()
        .filter(|f| matches!(f.verdict, Verdict::Phantom | Verdict::Typosquat(_)))
        .count();
    serde_json::to_string_pretty(&serde_json::json!({
        "checked": findings.len(),
        "flagged": flagged,
        "findings": items,
    }))
    .unwrap_or_else(|_| "{}".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Dep, Ecosystem};

    fn f(name: &str, v: Verdict) -> Finding {
        Finding {
            dep: Dep {
                name: name.into(),
                eco: Ecosystem::PyPI,
                source: "requirements.txt".into(),
            },
            verdict: v,
        }
    }

    #[test]
    fn clean_report() {
        let out = render_text(&[f("requests", Verdict::Ok)], false);
        assert!(out.contains("nothing phantom"));
    }

    #[test]
    fn phantom_shown() {
        let out = render_text(&[f("totally-made-up", Verdict::Phantom)], false);
        assert!(out.contains("phantom dependency"));
        assert!(out.contains("totally-made-up"));
    }

    #[test]
    fn typosquat_shown_with_suggestion() {
        let out = render_text(
            &[f("reqests", Verdict::Typosquat("requests".into()))],
            false,
        );
        assert!(out.contains("did you mean 'requests'?"));
    }

    #[test]
    fn json_shape() {
        let out = to_json(&[f("x", Verdict::Phantom)]);
        assert!(out.contains("\"flagged\": 1"));
        assert!(out.contains("\"verdict\": \"phantom\""));
    }
}
