//! attos-policy — org policy lint for the atto-os fleet (atto-os/.github).
//!
//! A repo manifest is checked against policy rules expressed as data
//! (`Rule` values), not hard-coded control flow. Adding a check means
//! adding a `Rule` to the table, not rewriting the linter.
//!
//! Conventions: receipts are PASS/FAIL per rule; lint order is stable
//! (rule table order), so two runs over the same manifest agree.

/// Input manifest describing one repository, as far as policy cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Manifest<'a> {
    pub name: &'a str,
    pub readme: &'a str,
    pub has_crate: bool,
    pub has_tests: bool,
}

/// One policy rule. Rules are data: the table below is the policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// README must be present and non-empty (whitespace only counts as empty).
    ReadmeNonEmpty,
    /// A Rust crate (Cargo.toml + src/) must be present.
    CratePresent,
    /// The crate must carry at least one test.
    TestsPresent,
}

/// The org-wide rule table (docs/POLICY-CHECKS.md). Order is stable.
pub fn rule_table() -> [Rule; 3] {
    [Rule::ReadmeNonEmpty, Rule::CratePresent, Rule::TestsPresent]
}

/// A single rule verdict for one rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
}

impl std::fmt::Display for Rule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Rule::ReadmeNonEmpty => "ReadmeNonEmpty",
            Rule::CratePresent => "CratePresent",
            Rule::TestsPresent => "TestsPresent",
        };
        write!(f, "{name}")
    }
}

impl std::fmt::Display for Verdict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verdict::Pass => write!(f, "PASS"),
            Verdict::Fail => write!(f, "FAIL"),
        }
    }
}

/// Outcome of evaluating one rule against one manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub rule: Rule,
    pub verdict: Verdict,
}

fn fails(rule: Rule, m: &Manifest) -> bool {
    match rule {
        Rule::ReadmeNonEmpty => m.readme.trim().is_empty(),
        Rule::CratePresent => !m.has_crate,
        Rule::TestsPresent => !m.has_tests,
    }
}

/// Lint a manifest against the rule table. One receipt per rule, in
/// table order; FAIL does not stop later rules (all findings reported).
pub fn lint(m: &Manifest) -> Vec<Receipt> {
    rule_table()
        .iter()
        .map(|&rule| Receipt {
            rule,
            verdict: if fails(rule, m) { Verdict::Fail } else { Verdict::Pass },
        })
        .collect()
}

/// True when every receipt passed — the gate a CI workflow checks.
pub fn all_passed(receipts: &[Receipt]) -> bool {
    receipts.iter().all(|r| r.verdict == Verdict::Pass)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> Manifest<'static> {
        Manifest { name: "atto-os-kernel", readme: "# kernel\n", has_crate: true, has_tests: true }
    }

    #[test]
    fn valid_manifest_passes_every_rule() {
        let receipts = lint(&manifest());
        assert_eq!(receipts.len(), 3);
        assert!(all_passed(&receipts));
    }

    #[test]
    fn missing_readme_fails_readme_rule_only() {
        let m = Manifest { readme: "   ", ..manifest() };
        let receipts = lint(&m);
        assert_eq!(receipts[0], Receipt { rule: Rule::ReadmeNonEmpty, verdict: Verdict::Fail });
        assert_eq!(receipts[1].verdict, Verdict::Pass);
        assert_eq!(receipts[2].verdict, Verdict::Pass);
        assert!(!all_passed(&receipts));
    }

    #[test]
    fn missing_crate_and_tests_report_all_findings() {
        let m = Manifest { has_crate: false, has_tests: false, ..manifest() };
        let receipts = lint(&m);
        assert_eq!(receipts[0].verdict, Verdict::Pass);
        assert_eq!(receipts[1].verdict, Verdict::Fail);
        assert_eq!(receipts[2].verdict, Verdict::Fail);
        assert!(!all_passed(&receipts));
    }

    #[test]
    fn rule_table_order_is_stable() {
        assert_eq!(rule_table(), [Rule::ReadmeNonEmpty, Rule::CratePresent, Rule::TestsPresent]);
    }
}
