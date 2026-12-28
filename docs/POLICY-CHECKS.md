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
reports both findings. `all_passed` is the CI gate.

## Runner

`src/main.rs` builds the `attos-policy` binary (std-only, no
dependencies):

- `attos-policy lint <repo-dir>` — lint one checkout: README body,
  `Cargo.toml` + `src/`, and a `#[test]` anywhere under `src/` or
  `tests/`. Exit 0 when all receipts PASS, 1 on any FAIL, 2 on
  usage/I/O errors.
- `attos-policy fleet <root-dir>` — lint every subdirectory of
  `<root-dir>` (one per repo), in sorted order; exit 1 if any repo
  fails.

The `fleet` job in `.github/workflows/ci.yml` shallow-clones every
public `atto-os` repo at its default branch and runs
`attos-policy fleet` over them. It needs no secrets: public repos,
plain https clones, and the default token only to list repo names.
The `fleet` check is a required status check on this repo's `main`,
alongside `test`.
