# Changelog

This project follows semantic versioning. Dates are taken from repository release history.

## Unreleased

## 1.1.0 - 2026-12-30

- Fix `internal_rate_of_return` to return `None` when bisection does not converge within the
  iteration budget instead of returning an unconverged midpoint estimate.
- Cap `human_development_index` dimension sub-indices and GNI per capita at UNDP goalposts so HDI
  remains within `0.0..=1.0`.
- Enforce preconditions in both debug and release builds across `weighted_score`, `imd_decile`
  (using integer `div_ceil`), `money_ratio` (explicit currency match), `blended_cost_per_transaction`
  (`u64` cohort sum to prevent `u32` overflow), and division-by-zero checks across public functions.
- Update methodology notes in documentation for HM Treasury's 2026 Green Book and NICE's April 2026
  QALY threshold band, and fix consumer quick-start dependencies to include `rust_decimal`.
- Raise MSRV to Rust `1.99` (pinned toolchain `1.101.0`), add `CITATION.cff`, and ship
  `/LICENSES/**/*` and `/spec/**/*` in the published crate.
- Switch the Creative Commons license option to `CC-BY-SA-4.0` and consolidate full license texts
  under `LICENSES/*/index.md`.
- Implement `spec/post-quantum-cryptography/index.md` with a cryptographic inventory in
  `SECURITY.md`, an explicit `ring` ban in `deny.toml`, and an automated runtime dependency check in
  `bin/ci`.
- Upgrade Criterion dev-dependency from `0.7` to `0.8`, align `bin/release` and
  `.github/workflows/release.yml` onto a single CI publication path, and update GitHub Actions
  workflows.

## 1.0.3 - 2026-11-19

- Enforce 100% function, line, and region test coverage.
- Add property and edge-case tests, cross-platform/nightly/security CI, documentation publishing,
  release automation, and expanded contributor documentation.
- Expand the demo binary to six calculations with `--help`.

## 1.0.2

- Use `rusty_money::Money` directly with a crate-wide single-currency invariant.
- Complete documentation, integration tests, and MSRV automation for the stable API.

## 1.0.1

- Correct release packaging and documentation details after the initial release.

## 1.0.0

- Publish the eight-module, 64-topic public-value calculation library and researched extensions.

Exact commit-level history is available in the repository log; earlier releases did not maintain
a standalone changelog.
