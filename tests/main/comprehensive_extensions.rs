//! Comprehensive tests for the metrics beyond the base 64 topics — see the "Extensions" section of
//! `spec/topics.md` for why each was added and its sources.

use public_value::economic_appraisal::{
    clears_qaly_threshold, disability_adjusted_life_years, internal_rate_of_return, qaly,
    real_value, value_of_statistical_life, years_lived_with_disability, years_of_life_lost,
};
use public_value::foundations::{leakage_adjustment, multiplier_effect};
use public_value::performance_metrics::net_promoter_score;
use public_value::societal_indicators::{
    atkinson_inequality_measure, gini_coefficient, human_development_index, ihdi_loss_percentage,
    inequality_adjusted_dimension_index, inequality_adjusted_hdi,
};
use public_value::units::Percentage;
use rust_decimal_macros::dec;
use rusty_money::{Money, iso};

/// QALY: a treatment gaining 5 years at 0.7 utility, for £100,000, against a comparator gaining 3
/// years at 0.7 utility for £30,000, gives an ICER of £50,000/QALY — above NICE's April 2026
/// standard £25,000–£35,000 band, while clearing a £51,000 higher threshold.
#[test]
fn qaly_and_nice_threshold() {
    let qalys_treatment = qaly(5.0, 0.7);
    let qalys_comparator = qaly(3.0, 0.7);
    assert!((qalys_treatment - 3.5).abs() < 1e-9);
    assert!((qalys_comparator - 2.1).abs() < 1e-9);

    let incremental_qalys = qalys_treatment - qalys_comparator;
    assert!((incremental_qalys - 1.4).abs() < 1e-9);
    let incremental_cost = Money::from_decimal(dec!(100_000), iso::USD)
        .sub(Money::from_decimal(dec!(30_000), iso::USD))
        .unwrap();
    assert_eq!(*incremental_cost.amount(), dec!(70_000));

    let cost_per_incremental_qaly = incremental_cost.div(dec!(1.4)).unwrap(); // £70,000 / 1.4 QALYs
    assert!((cost_per_incremental_qaly.amount() - dec!(50_000)).abs() < dec!(1));
    assert!(clears_qaly_threshold(
        cost_per_incremental_qaly,
        Money::from_decimal(dec!(51_000), iso::USD)
    ));
    assert!(!clears_qaly_threshold(
        cost_per_incremental_qaly,
        Money::from_decimal(dec!(35_000), iso::USD)
    ));
}

/// DALY: years of life lost plus years lived with disability.
#[test]
fn daly_components() {
    let yll = years_of_life_lost(40, 30.0);
    let yld = years_lived_with_disability(500, 4.0, 0.2);
    let daly = disability_adjusted_life_years(yll, yld);

    assert!((yll - 1_200.0).abs() < 1e-9);
    assert!((yld - 400.0).abs() < 1e-9);
    assert!((daly - 1_600.0).abs() < 1e-9);
}

/// Gini coefficient: a moderately unequal quintile income distribution.
#[test]
fn gini_coefficient_quintile_distribution() {
    let perfectly_equal = gini_coefficient(&[0.2, 0.4, 0.6, 0.8, 1.0], &[0.2, 0.4, 0.6, 0.8, 1.0]);
    let unequal = gini_coefficient(&[0.2, 0.4, 0.6, 0.8, 1.0], &[0.04, 0.14, 0.30, 0.54, 1.00]);

    assert!(perfectly_equal.abs() < 1e-9);
    assert!((unequal - 0.392).abs() < 0.001);
    assert!(unequal > perfectly_equal);
}

/// IHDI: the middle-income-country HDI worked example, discounted by illustrative per-dimension
/// Atkinson inequality measures.
#[test]
fn inequality_adjusted_hdi_example() {
    let hdi = human_development_index(72.0, 8.0, 13.0, 12_000.0);

    let a_health = atkinson_inequality_measure(0.95, 1.0);
    let a_education = atkinson_inequality_measure(0.90, 1.0);
    let a_income = atkinson_inequality_measure(0.80, 1.0);
    assert!((a_health - 0.05).abs() < 1e-9);

    let ihdi = inequality_adjusted_hdi(
        inequality_adjusted_dimension_index(hdi.life_expectancy_index, a_health),
        inequality_adjusted_dimension_index(hdi.education_index, a_education),
        inequality_adjusted_dimension_index(hdi.income_index, a_income),
    );
    assert!((ihdi - 0.6287).abs() < 0.001);
    assert!(ihdi < hdi.hdi); // IHDI never exceeds HDI once any dimension has inequality

    let loss = ihdi_loss_percentage(hdi.hdi, ihdi);
    assert!((loss.as_percent() - 11.89).abs() < 0.1);
}

/// Net Promoter Score: a citizen-satisfaction survey read through the promoter/detractor lens.
#[test]
fn net_promoter_score_citizen_survey() {
    let nps = net_promoter_score(620, 180, 1_000);
    assert!((nps - 44.0).abs() < 1e-9);

    // All-promoter and all-detractor edge cases land on the scale's endpoints.
    assert!((net_promoter_score(1_000, 0, 1_000) - 100.0).abs() < 1e-9);
    assert!((net_promoter_score(0, 1_000, 1_000) - -100.0).abs() < 1e-9);
}

/// Leakage and multiplier: completing `additionality-and-deadweight`'s full net-impact sequence
/// (gross − deadweight − displacement − leakage, × multiplier).
#[test]
fn leakage_and_multiplier_effect() {
    let net_of_leakage = leakage_adjustment(100.0, Percentage::from_percent(20.0));
    assert!((net_of_leakage - 80.0).abs() < 1e-9);

    // IMPLAN-style worked example: a direct effect of 200 jobs with a 1.25 multiplier.
    let total_effect = multiplier_effect(200.0, 1.25);
    assert!((total_effect - 250.0).abs() < 1e-9);
}

/// Real value: converting a nominal amount to real (base-year) terms via a price index, completing
/// `social-discount-rate`'s pitfall against mixing real and nominal cash flows.
#[test]
fn real_value_price_index_conversion() {
    let real = real_value(
        Money::from_decimal(dec!(1_150_000), iso::USD),
        dec!(100),
        dec!(115),
    );
    assert_eq!(*real.amount(), dec!(1_000_000));

    // A price index unchanged from the base year leaves the nominal value untouched.
    let unchanged = real_value(
        Money::from_decimal(dec!(500_000), iso::USD),
        dec!(100),
        dec!(100),
    );
    assert_eq!(*unchanged.amount(), dec!(500_000));
}

/// Value of a Statistical Life: the wage-risk hedonic method reconciles with HM Treasury's
/// published ≈£2.1m figure (already cited as a given input in `social-cost-benefit-analysis`).
#[test]
fn value_of_statistical_life_wage_risk_method() {
    let vsl = value_of_statistical_life(Money::from_decimal(dec!(210), iso::USD), 0.0001);
    assert_eq!(vsl.amount().round_dp(0), dec!(2_100_000));
}

/// Internal Rate of Return: the standard companion to net present value in a `FiveCaseModel`
/// economic case, found by bisection over classic textbook cash-flow series.
#[test]
fn internal_rate_of_return_textbook_series() {
    let irr = internal_rate_of_return(&[-1_000.0, 500.0, 500.0, 500.0], 1e-9, 200).unwrap();
    assert!((irr - 0.2338).abs() < 0.001);

    // Exact 10% return on a 100 outlay returning 110 after one period.
    let exact_ten_percent = internal_rate_of_return(&[-100.0, 110.0], 1e-9, 200).unwrap();
    assert!((exact_ten_percent - 0.10).abs() < 1e-9);

    // An insufficient iteration budget returns `None` rather than an unconverged midpoint.
    assert_eq!(internal_rate_of_return(&[-100.0, 110.0], 1e-9, 1), None);

    // An all-positive cash-flow series has no real discount rate that zeroes its NPV.
    assert!(internal_rate_of_return(&[1_000.0, 500.0, 500.0], 1e-9, 200).is_none());
}
