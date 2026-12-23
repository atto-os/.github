# Policy Checks (attos-policy)

## Rules as data

The org policy is a table of `Rule` values (`rule_table()`), not
hard-coded control flow. A check is FAIL when its `fails` predicate
fires on the manifest. Adding a rule means extending the table — the
linter itself does not change.

## Manifest

`Manifest` carries only what policy can see: repo name, README body,
crate presence, test presence. Whitespace-only READMEs count as empty
(`trim().is_empty()`), so an empty heading is not a readme.

## Receipts

`lint` produces one `Receipt` per rule, in table order. FAIL does not
short-circuit: a manifest with both missing crate and missing tests
reports both findings. `all_passed` is the CI gate; the workflow in
this repo runs it over every fleet repo's manifest.
