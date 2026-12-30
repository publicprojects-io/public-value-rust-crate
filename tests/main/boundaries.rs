//! Boundary cases: each test fails if the comparison or operator it covers is
//! changed, as found by `cargo mutants`.

use public_value::economic_appraisal::internal_rate_of_return;
use public_value::foundations::attribution_shares_valid;
use public_value::performance_metrics::{
    LegitimacyTriangulation, PerformanceAccountability, PublicValueScorecard,
};
use public_value::philanthropy_metrics::donor_return_on_investment;
use public_value::societal_indicators::{atkinson_inequality_measure, imd_decile};
use public_value::units::{Money, Percentage, iso};
use rust_decimal_macros::dec;

#[test]
fn irr_stops_at_the_first_rate_inside_the_tolerance() {
    let first = f64::midpoint(-0.99, 10.0);
    let found = internal_rate_of_return(&[-100.0, 110.0], 1e12, 50);
    assert_eq!(found, Some(first));
}

#[test]
fn irr_tolerance_is_exclusive() {
    let first = f64::midpoint(-0.99, 10.0);
    let exactly: f64 = [-100.0_f64, 110.0]
        .iter()
        .enumerate()
        .map(|(period, flow)| flow / (1.0 + first).powi(i32::try_from(period).unwrap()))
        .sum();
    let found = internal_rate_of_return(&[-100.0, 110.0], exactly.abs(), 2);
    assert_ne!(found, Some(first));
}

#[test]
fn shares_that_exactly_reach_the_total_are_valid() {
    assert!(attribution_shares_valid(&[0.5, 0.5], 1.0));
}

fn scorecard(outcome: f64, cost: Money) -> PublicValueScorecard {
    PublicValueScorecard {
        mission_outcome_rate: Percentage::from_percent(outcome),
        mission_outcome_target: Percentage::from_percent(65.0),
        stewardship_cost_per_episode: cost,
        stewardship_budgeted_cost_per_episode: Money::from_decimal(dec!(2_000), iso::USD),
        process_staff_vacancy_rate: Percentage::from_percent(10.0),
        process_caseload: 23,
        process_safe_caseload_ceiling: 25,
    }
}

#[test]
fn headline_success_needs_both_the_outcome_and_the_cost() {
    let within = Money::from_decimal(dec!(1_850), iso::USD);
    let over = Money::from_decimal(dec!(2_100), iso::USD);
    assert!(!scorecard(60.0, within).looks_like_a_success_on_headline_numbers());
    assert!(!scorecard(68.0, over).looks_like_a_success_on_headline_numbers());
}

#[test]
fn a_vacancy_rate_at_the_threshold_is_not_a_risk() {
    let card = scorecard(68.0, Money::from_decimal(dec!(1_850), iso::USD));
    assert!(!card.has_hidden_staffing_risk(Percentage::from_percent(10.0)));
}

#[test]
fn missed_activity_target() {
    let programme = PerformanceAccountability {
        activity_achieved: 99,
        activity_target: 100,
        completion_rate: Percentage::from_percent(50.0),
        outcome_rate: Percentage::from_percent(50.0),
        comparison_group_outcome_rate: Percentage::from_percent(40.0),
    };
    assert!(!programme.met_activity_target());
}

#[test]
fn an_unchanged_signal_does_not_converge() {
    let worse = LegitimacyTriangulation {
        trust_index: Percentage::from_percent(58.0),
        trust_index_prior: Percentage::from_percent(64.0),
        upheld_complaints_per_1000: 4.2,
        upheld_complaints_per_1000_prior: 3.1,
        ombudsman_uphold_rate: Percentage::from_percent(61.0),
        ombudsman_uphold_rate_prior: Percentage::from_percent(48.0),
    };
    let same_complaints = LegitimacyTriangulation {
        upheld_complaints_per_1000_prior: 4.2,
        ..worse
    };
    let same_ombudsman = LegitimacyTriangulation {
        ombudsman_uphold_rate_prior: Percentage::from_percent(61.0),
        ..worse
    };
    assert!(!same_complaints.converging_negative_signal());
    assert!(!same_ombudsman.converging_negative_signal());
}

#[test]
fn donor_return_subtracts_the_counterfactual() {
    let gift = Money::from_decimal(dec!(1_000), iso::USD);
    assert!((donor_return_on_investment(20.0, 5.0, gift) - 0.015).abs() < 1e-9);
}

#[test]
fn the_least_deprived_area_is_in_decile_ten() {
    assert_eq!(imd_decile(32_844, 32_844), 10);
}

#[test]
fn atkinson_measure_divides_the_means() {
    assert!((atkinson_inequality_measure(1.0, 2.0) - 0.5).abs() < 1e-9);
}
