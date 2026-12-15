# AttoOS engineering policy

AttoOS is a headless real-time operating system for AttoLang and Volucro, not a desktop distribution. Prefer Atto, then Rust (no_std for freestanding runtime code), then C++; use minimal C/assembly glue where necessary. Record the reason for foreign code. Host-side verification tools may use a suitable language.

Use atto-lang/atto-spec for language semantics and volucro/tenant-spec for protection-domain contracts. Do not fork either. Keep the production kernel independent of host OS, simulator and compiler.

Require exact source/tree, named toolchain/target, nonzero executed tests, negative cases and honest PASS/FAIL/UNSUPPORTED/NOT_EXECUTED receipts. Model checks are not implementation proofs; QEMU timing is not WCET evidence. Do not weaken branch protections or required checks. Resolve conflicts semantically and retest. Private CI mirrors require an authorized private destination, no secrets in trees, verified source bytes, least privilege and cleanup; do not bypass required source checks.

Do not claim hard real-time or hostile tenant isolation until independently established for the declared hardware and configuration. Keep application actor identity separate from protection-domain authority.
