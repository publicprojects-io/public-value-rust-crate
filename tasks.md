# Tasks

Prioritized assessment and action plan consolidated from the repository's prior audits
(`code-and-dependencies`, `benchmarks`, `gpt-6-2-astra-high`, and `mistral-medium-3-5-high`
plus its resolution). Those audit files have been retired now that their findings are tracked here.

## Assessment and advice

The library itself is in strong shape for a `1.1.0` release:

- **Correctness and safety:** All four P1 defects from the production-readiness audit (unconverged
  IRR returning a bogus rate, HDI exceeding `1.0` above upper goalposts, release-only unchecked
  preconditions in `weighted_score` / `imd_decile` / denominator checks, and `blended_cost_per_transaction`
  `u32` cohort overflow) are fixed and covered by unit, integration, doctest, and property tests at
  100% function, line, and region coverage.
- **Methodology currency:** Doc comments now clearly distinguish historical source worked examples
  (e.g. 2022 HM Treasury Green Book 3.5% rate, 2019-price WELLBY) from current guidance (2026 Green
  Book 3.0% rate, April 2026 NICE QALY band) while keeping rates caller-supplied.
- **Supply chain and licensing:** Runtime dependencies remain minimal (`rust_decimal`,
  `rust_decimal_macros`, `rusty-money`). `SECURITY.md`, `deny.toml`, and `bin/ci` enforce the
  cryptographic inventory and ban `ring` per `spec/post-quantum-cryptography/index.md`. The seventh
  license option is updated to `CC-BY-SA-4.0`, and `LICENSES/*/index.md` is the single authoritative
  set of full license texts.
- **Recommendation:** Avoid reopening architectural items that were explicitly declined against
  `spec/architecture.md` (wrapping `Money`, adding `serde` on a foreign alias, replacing
  invariant-backed `expect` with a generic error enum). Focus remaining effort on release
  publication, CI verification after pushing workflow updates, and periodic methodology/dependency
  reviews.

## Remaining and external tasks

### P1 — Release `1.1.0`

- [ ] **Publish `public-value` `1.1.0` via the single CI release path.** After maintainer review and
  commit, run `PUBLISH=1 make release VERSION=1.1.0` (which runs `bin/release 1.1.0`, validates
  `Cargo.toml`, `CITATION.cff`, `CHANGELOG.md`, `bin/ci`, `cargo package --locked`, and
  `cargo publish --locked --dry-run`, then pushes signed tag `v1.1.0` so
  `.github/workflows/release.yml` performs the sole `cargo publish --locked`).
- [ ] **Smoke-test the literal `README.md` quick start against the published `1.1.0` crate** in a
  fresh temporary Cargo project to verify downstream consumer onboarding end to end.

### P2 — CI, hosting, and ongoing maintenance

- [ ] **Verify updated GitHub Actions workflows after push.** Confirm `ci.yml`, `docs.yml`
  (GitHub Pages deployment), `mutants.yml`, `release.yml`, and `security.yml` run cleanly with
  the upgraded action versions (`actions/checkout@v7`, `actions/configure-pages@v6`,
  `actions/upload-pages-artifact@v5`, `actions/deploy-pages@v5`).
- [ ] **Configure `CODECOV_TOKEN` repository secret (optional).** `.github/workflows/ci.yml`
  generates `target/lcov.info` and gracefully skips Codecov upload when `CODECOV_TOKEN` is unset;
  add the secret if external coverage hosting is desired.
- [ ] **Annual methodology, MSRV, and cryptographic-inventory review.** Re-check published policy
  thresholds (HM Treasury Green Book, NICE QALY, UNDP HDI), review the MSRV window (currently N-2 =
  `1.99` for Rust `1.101.0`), and verify `SECURITY.md` against `spec/post-quantum-cryptography/index.md`
  whenever runtime dependencies change.

### P3 — Optional quality and community items

- [ ] **Run periodic local `cargo fuzz run money_arithmetic` sessions** on nightly Rust (documented
  in `fuzz/README.md`; intentionally outside standard PR CI).
- [ ] **List public adopters in `README.md`** only if external users request listing.

## Completed audit tasks

### Production-readiness audit (`gpt-6-2-astra-high`)

- [x] **IRR convergence (`src/economic_appraisal.rs`):** `internal_rate_of_return` now returns
  `None` when the iteration budget expires before meeting tolerance instead of returning an
  unconverged midpoint estimate.
- [x] **HDI goalpost clamping (`src/societal_indicators.rs`):** `human_development_index` clamps
  life expectancy (`20..=85`), mean schooling (`0..=15`), expected schooling (`0..=18`), and GNI
  per capita (`100..=75_000`) per UNDP technical notes so HDI stays in `0.0..=1.0`.
- [x] **Release-build precondition checks:** Upgraded `weighted_score` from `debug_assert_eq!` to
  `assert_eq!`; rewrote `imd_decile` with integer `div_ceil` and explicit `total_areas > 0` /
  `1..=total_areas` assertions; added explicit zero-denominator assertions across public functions
  in `delivery_connection`, `foundations`, `performance_metrics`, `philanthropy_metrics`, and
  `societal_indicators`.
- [x] **Cohort overflow and currency safety:** Widened cohort addition to `u64` in
  `blended_cost_per_transaction` (`src/digital_government.rs`); added explicit currency-equality
  assertion in `money_ratio` (`src/units.rs`).
- [x] **Consumer quick start and single release path:** Added `rust_decimal = "1"` to `README.md`
  and `docs/tutorials/getting-started.md`; aligned `bin/release` and `.github/workflows/release.yml`
  so only the tag-triggered workflow publishes to crates.io and both verify `Cargo.toml`,
  `CITATION.cff`, and `CHANGELOG.md`.
- [x] **Packaging, metadata, and methodology notes:** Shipped `CITATION.cff`, `/LICENSES/**/*`, and
  `/spec/**/*` in `Cargo.toml` `include`; updated Green Book 2026 / NICE April 2026 notes in docs;
  updated MSRV to `1.99` (pinned toolchain `1.101.0`).

### Code, dependency, benchmark, and backlog audits

- [x] **Code and dependency review:** Verified zero first-party `unsafe` blocks, zero library
  I/O/network/date handling, documented `expect` invariants, minimal direct dependencies, narrow
  justified `#[allow]` attributes, and 100% function/line/region coverage via `bin/test-coverage`.
- [x] **Benchmark suite (`benches/public_api.rs`):** Upgraded to Criterion `0.8` using
  `std::hint::black_box`, covering representative hot paths across all 8 category modules plus
  `units::money_ratio`; timings remain generated locally via `make test-benchmarks` (see
  `docs/performance.md`).
- [x] **Onboarding, docs, testing, and CI (`mistral-medium-3-5-high`):** Completed getting-started
  and porting tutorials, cheat sheet, FAQ, mathematical foundations, glossary, references,
  limitations, performance notes, spreadsheet migration guide, demo binary (`--help`),
  `examples/module_tour.rs`, Proptest properties, `cargo-fuzz` target (`money_arithmetic`),
  `cargo-mutants` workflow, cross-platform/MSRV/nightly/security/docs CI, and `llms.txt`/`llms.json`.
- [x] **License transition and post-quantum cryptography spec:** Switched the Creative Commons
  license option to `CC-BY-SA-4.0` across `spec/licenses/index.md`, `LICENSES/`, `LICENSE.md`,
  `Cargo.toml`, `CITATION.cff`, and `README.md`; removed duplicate root `LICENSE-*.md` files; added
  cryptographic inventory in `SECURITY.md`, explicit `ring` ban in `deny.toml`, and automated
  runtime dependency check in `bin/ci`.

## Intentionally declined recommendations (closed decisions)

Recorded from prior backlog triage so future contributors do not reopen them without an explicit
change to `spec/architecture.md`:

- **No `Money` wrapper or `serde` traits on `Money`:** `Money` is a direct alias of
  `rusty_money::Money` by spec; orphan rules forbid implementing foreign traits without a wrapper.
- **No `PublicValueError` enum replacing invariant `expect`:** The spec requires invariant-backed
  `expect` calls for the single-currency invariant and documented `# Panics` paths.
- **No implicit `From<f64>` or `ToDecimal` on `Ratio`/`Percentage`:** Explicit constructors
  preserve unit distinctions and avoid implying decimal precision for `f64` transcendental outputs.
- **No speculative builders, validation traits, `Display`/`dump`/logging, or global caches:**
  Pure, fast in-memory calculations stay minimal and source-shaped.
- **No split `tests/unit|integration|property|fuzz` reorganization or fixture/snapshot layers:**
  `tests/main/comprehensive_group1..8.rs` mirrors `spec/topics.md`, and 120+ doctests directly
  verify worked-example outputs.
- **No unrequested community/marketing artifacts:** Videos, workshops, blogs, talks, `CONTRIBUTORS.md`,
  `FUNDING.yml`, `STARGAZERS.md`, and synthetic governance files are out of scope.
