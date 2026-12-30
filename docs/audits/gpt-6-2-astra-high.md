[**Production-readiness audit and 14 prioritized coding tasks**](/Users/jph/git/publicprojects-io/public-value-rust-crate/docs/audits/gpt-6-2-astra-high.md)

**I would fix the IRR and HDI calculations before using this version for investment decisions or published comparisons.** The crate passed 8 unit tests, 83 integration tests and 121 doctests in both debug and release. It also passed its 100% function, line and region coverage gate. Separate calls through the public API exposed failures those tests miss.

| Priority | Finding | Acceptance criterion |
| --- | --- | --- |
| P1 | **IRR reports an unconverged estimate as a return.** For an outlay of 100 and a repayment of 110, one iteration returns **450.5%**. The exact return is **10%**. | Return `None` when the iteration budget expires and recover 10% with a sufficient budget. |
| P1 | **HDI exceeds its maximum.** At the health and schooling goalposts, doubling income from 75,000 to 150,000 produces an HDI of **1.03375**. | Both incomes produce an HDI of 1.0 under the published methodology. [UNDP technical note](https://hdr.undp.org/sites/default/files/2025_HDR/HDR25_Technical_Notes.pdf) |
| P1 | **Invalid inputs can become reportable scores.** Release builds silently drop unmatched criteria from a weighted score. A zero-population deprivation ranking can return decile **4,294,967,295**. | Enforce the documented constraints in both build profiles and test the public entry points. |
| P1 | **The consumer and release paths both need repair.** The README example fails in a fresh crate because its manifest omits `rust_decimal`. The release script and tag workflow can both attempt publication. | Run the literal quick start against the packaged crate and give one workflow responsibility for publishing. |

The report also covers outdated Green Book assumptions, a release-only cohort-cost overflow, mixed-currency ratios, missing license and specification files in the package, and broken contributor commands. Each task identifies the affected files, evidence, proposed change and pass condition.

Verification ran locally on Apple Silicon macOS, including checks on the declared Rust 1.98 minimum. External methodology review sampled HDI, UK appraisal and cost-effectiveness guidance. The audit report was the only repository file I wrote.