# public-value

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0%20OR%20BSD--3--Clause%20OR%20GPL--2.0--only%20OR%20GPL--3.0--only%20OR%20OGL--UK--3.0%20OR%20CC--BY--SA--4.0-blue)](#license)
[![CI](https://github.com/publicprojects-io/public-value-rust-crate/actions/workflows/ci.yml/badge.svg)](https://github.com/publicprojects-io/public-value-rust-crate/actions/workflows/ci.yml)
[![Coverage](https://img.shields.io/badge/coverage-100%25-brightgreen)](Makefile)

Public value models, structs, and calculations for software engineers building for governmental and
social sector organizations: value for money, cost-benefit and cost-effectiveness analysis, social
return on investment, the Human Development Index, DORA-metrics-to-public-value translation, and 59
other formulas and frameworks, each ported with a worked example from
[`public-value-metrics`](https://github.com/public-value-metrics/public-value-metrics) — plus 16
independently researched extensions (QALYs, DALYs, the Gini coefficient, the Inequality-adjusted
HDI, Net Promoter Score, leakage/multiplier effects, real-value conversion, the Value of a
Statistical Life, Internal Rate of Return) that complete connections the source topics reference
but don't implement. See [`spec/topics.md`](spec/topics.md#extensions-beyond-the-base-64-topics).

```toml
[dependencies]
public-value = "1.1"
rust_decimal = "1"
rust_decimal_macros = "1"
rusty-money = "0.5"
```

## Quick start

```rust
use public_value::philanthropy_metrics::cost_per_outcome;
use rust_decimal_macros::dec;
use rusty_money::{iso, Money};

// £450,000 spent; 630 households achieved food security (not just received a food parcel).
let cost = cost_per_outcome(Money::from_decimal(dec!(450_000), iso::USD), 630);
println!("Cost per outcome: {cost}"); // $714.29
```

Every public function and type carries a doctest reproducing a real worked example from the source
material — read the [generated rustdoc](https://docs.rs/public-value) or a module's source for the
worked numbers behind any calculation.

## Quick examples

- **SROI:** `sroi_ratio($359,070, $250,000)` → `1.44:1`.
- **Cost per outcome:** `cost_per_outcome($450,000, 630)` → `$714.29`.
- **Net public value:** `net_public_value($900,000, $650,000)` → `$250,000`.
- **Human development:** `human_development_index(72, 8, 13, 12_000)` → the source example's HDI.
- **Cost of delay:** `cost_of_delay_per_week($520,000)` → `$10,000/week`.

Run all six calculations in the bundled demo, or display its usage:

```sh
cargo run --quiet
cargo run --quiet -- --help
```

For complete imports and a multi-step worked appraisal, follow the
[getting-started tutorial](docs/tutorials/getting-started.md). The [cheat sheet](docs/cheat-sheet.md)
is the shortest API index; the [FAQ](FAQ.md) explains design choices.

## Why a crate, not just a spreadsheet

Public value calculations get re-derived, by hand, in a spreadsheet, for every business case, grant
application, and procurement bid — which is exactly how a deadweight adjustment gets silently
dropped from an SROI ratio, or a discount rate gets applied inconsistently across two options in
the same appraisal. This crate gives those calculations a typed, tested, version-controlled home:

- **[`units`](src/units.rs)** — shared `Money` (backed by [`rusty_money`](https://docs.rs/rusty-money),
  not a bare `f64` or `Decimal`, so repeated addition and percentage scaling stay exact; every value
  is tagged with a fixed internal working currency, `USD`, so arithmetic never hits a currency
  mismatch — see the module's rustdoc), `Ratio`, and `Percentage` newtypes, so a ratio and a
  percentage and a money amount can't be swapped by accident at a call site.
- **Worked-example doctests** — every public item's rustdoc reproduces an actual number from its
  source topic's worked example, not an invented one, so the documentation is also a regression
  test.
- **`#![deny(missing_docs)]` and `#![deny(clippy::pedantic)]`** — every public item is documented,
  and the lint bar stays high as the crate grows.

## Modules

Each module below is one category from the source material; each public item is one topic. See
[`spec/topics.md`](spec/topics.md) for the full topic-to-symbol mapping and
[`spec/architecture.md`](spec/architecture.md) for the conventions every module follows.

### [`foundations`](src/foundations.rs) — public value foundations

`StrategicTriangle`, `ValueForMoneyOption`, `net_public_value`, `discount_factor`/`present_value`,
`distributional_weight`/`weighted_benefit`, `net_additional_outcomes`, `net_additional_impact`,
`difference_in_differences`, plus `leakage_adjustment`/`multiplier_effect` completing the
additionality-and-deadweight net-impact chain (extensions).

### [`economic_appraisal`](src/economic_appraisal.rs) — governmental economic appraisal

`FiveCaseModel`, `annuity_factor`, `net_present_social_value`/`benefit_cost_ratio`,
`cost_effectiveness_ratio`/`incremental_cost_effectiveness_ratio`, `weighted_score`,
`wellbys`/`monetize_wellbys`, `aggregate_stated_preference_value`, `hedonic_implicit_price`,
`travel_cost_annual_value`, `shadow_carbon_benefit`, `shadow_wage_rate`, plus five extensions
completing connections these formulas reference but don't implement: `qaly`/`clears_qaly_threshold`,
`years_of_life_lost`/`years_lived_with_disability`/`disability_adjusted_life_years`, `real_value`,
`value_of_statistical_life`, and `internal_rate_of_return` (see
[Extensions](spec/topics.md#extensions-beyond-the-base-64-topics)).

### [`impact_measurement`](src/impact_measurement.rs) — social value and impact measurement

`sroi_ratio`, `TheoryOfChange`, `LogicModel`, `net_outcome_uplift`,
`proportional_social_value_score`, `applied_unit_cost_value`, `propensity_score_matching_impact`,
`CombinedDiagnosis`/`diagnose`.

### [`performance_metrics`](src/performance_metrics.rs) — governmental performance and delivery metrics

`kpi_percentage`, `PublicValueScorecard`, `PerformanceAccountability`, `payment_by_results_total`,
`productivity_growth_percentage_points`, `net_satisfaction`, `channel_shift_saving`,
`failure_demand_cost`, `LegitimacyTriangulation`, `net_promoter_score` (extension).

### [`philanthropy_metrics`](src/philanthropy_metrics.rs) — social sector and philanthropy metrics

`cost_per_outcome`, `cost_per_beneficiary`, `BlendedValue`,
`effective_altruism_cost_effectiveness`, `charity_overhead_ratio`, `donor_return_on_investment`,
`bespoke_reporting_relationships`/`standardized_reporting_mappings`, `volunteer_time_value`.

### [`digital_government`](src/digital_government.rs) — public value in digital government

`ServiceAssessment`, `gross_channel_shift_saving`/`fte_released`, `blended_cost_per_transaction`,
`platform_adoption_saving`, `cost_avoided_open_data_value`, `annualized_loss_expectancy`,
`security_control_value`, `net_ai_value`.

### [`societal_indicators`](src/societal_indicators.rs) — wellbeing, equity and societal indicators

`genuine_progress_indicator`, `human_development_index`, `multidimensional_poverty_index`,
`imd_composite_score`/`imd_decile`, `social_capital_pillar_gap`, `ecosystem_asset_value`,
`present_value_across_schedule`, plus `gini_coefficient` and the Inequality-adjusted HDI
(`atkinson_inequality_measure`, `inequality_adjusted_dimension_index`, `inequality_adjusted_hdi`,
`ihdi_loss_percentage`) (extensions).

### [`delivery_connection`](src/delivery_connection.rs) — software engineering and digital delivery connection

`cost_of_delay_per_week`, `lead_time_value_pulled_forward`/`fewer_failed_changes`, `cycle_time`,
`flow_efficiency`, `technical_debt_principal`/`interest_reduction`, `total_cost_of_ownership`,
`risk_adjusted_build_cost`, `realization_rate`, `ai_capacity_value`.

## Testing this crate

Minimum supported Rust version (MSRV): 1.99.

```sh
cargo test                          # unit + integration + doctests
cargo clippy --all-targets -- -D warnings
cargo doc --no-deps --open
make test-coverage                       # enforces 100% function, line, and region coverage
```

`tests/main/comprehensive_group1.rs` through `comprehensive_group8.rs` mirror the module list above
— one file per category, one test per topic. `tests/main/comprehensive_extensions.rs` covers the
extensions, and `tests/main/properties_and_edges.rs` covers cross-module properties and edge cases.

## Source and scope

The domain content (definitions, formulas, worked examples) is ported from
[`public-value-metrics`](https://github.com/public-value-metrics/public-value-metrics)'s canonical
`en-gb-oxendict` locale. This crate deliberately does not port that project's locale-translation
infrastructure or its SvelteKit documentation site — it is a calculation library, not a book or a
website. See [`spec/architecture.md`](spec/architecture.md) for what was and wasn't carried over and
why.

## Project information

- [Changelog](CHANGELOG.md)
- [Roadmap](ROADMAP.md)
- [Development guide](DEVELOPMENT.md)
- [Security policy](SECURITY.md)
- [Glossary](GLOSSARY.md) and [references](REFERENCES.md)

No external adopters have asked to be listed yet. If you use the crate in a public project, open a
pull request adding a link here; private and internal use never needs to be disclosed.

## License

Licensed, at your option, under any of the seven licenses listed in [LICENSE.md](LICENSE.md)
(full texts in [LICENSES/](LICENSES/)):

- MIT ([LICENSES/mit/index.md](LICENSES/mit/index.md))
- Apache-2.0 ([LICENSES/apache-2.0/index.md](LICENSES/apache-2.0/index.md))
- BSD-3-Clause ([LICENSES/bsd-3-clause/index.md](LICENSES/bsd-3-clause/index.md))
- GPL-2.0-only ([LICENSES/gpl-2.0-only/index.md](LICENSES/gpl-2.0-only/index.md))
- GPL-3.0-only ([LICENSES/gpl-3.0-only/index.md](LICENSES/gpl-3.0-only/index.md))
- OGL-UK-3.0 ([LICENSES/ogl-uk-3.0/index.md](LICENSES/ogl-uk-3.0/index.md), [UK Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/))
- CC-BY-SA-4.0 ([LICENSES/cc-by-sa-4.0/index.md](LICENSES/cc-by-sa-4.0/index.md), [Creative Commons Attribution Share Alike 4.0 International](https://creativecommons.org/licenses/by-sa/4.0/))
