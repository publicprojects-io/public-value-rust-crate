//! Cross-module properties and edge cases that complement the source worked examples.

use proptest::prelude::*;
use public_value::delivery_connection::{
    cycle_time, flow_efficiency, realization_rate, technical_debt_ratio,
};
use public_value::digital_government::{
    ServiceAssessment, blended_cost_per_transaction, fte_released,
};
use public_value::economic_appraisal::{
    FiveCaseModel, annuity_factor, cost_effectiveness_ratio, incremental_cost_effectiveness_ratio,
    internal_rate_of_return, real_value, value_of_statistical_life, weighted_score,
};
use public_value::foundations::discount_factor;
use public_value::impact_measurement::{
    CombinedDiagnosis, LogicModel, assumption_hold_rate, diagnose,
};
use public_value::performance_metrics::{
    LegitimacyTriangulation, PublicValueScorecard, kpi_percentage, net_promoter_score,
    net_satisfaction, productivity_growth_percentage_points,
};
use public_value::philanthropy_metrics::{
    bespoke_reporting_relationships, cost_per_beneficiary, cost_per_outcome,
    donor_return_on_investment, standardized_reporting_mappings,
};
use public_value::societal_indicators::{
    atkinson_inequality_measure, gini_coefficient, human_development_index, ihdi_loss_percentage,
    imd_decile, mpi_headcount_ratio,
};
use public_value::units::{Money, Percentage, iso, money_ratio};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

proptest! {
    #[test]
    fn money_ratios_are_reciprocal(a in 1_i64..1_000_000, b in 1_i64..1_000_000) {
        let a = Money::from_decimal(Decimal::from(a), iso::USD);
        let b = Money::from_decimal(Decimal::from(b), iso::USD);

        let forward = money_ratio(a, b).value();
        let reverse = money_ratio(b, a).value();

        prop_assert!((forward * reverse - 1.0).abs() < 1e-10);
    }

    #[test]
    fn discount_factor_increases_with_the_rate(
        lower_basis_points in 0_i64..1_000,
        rate_gap_basis_points in 1_i64..1_000,
        years in 1_u32..100,
    ) {
        let lower = Decimal::new(lower_basis_points, 4);
        let higher = Decimal::new(lower_basis_points + rate_gap_basis_points, 4);

        // A larger discount factor means the corresponding present value decreases.
        prop_assert!(discount_factor(lower, years) < discount_factor(higher, years));
    }

    #[test]
    fn gini_is_bounded_for_non_negative_distributions(
        mut incomes in proptest::collection::vec(1_u32..100_000, 1..30),
    ) {
        incomes.sort_unstable();
        let population = f64::from(u32::try_from(incomes.len()).expect("test vector length fits u32"));
        let total_income = incomes.iter().map(|&income| f64::from(income)).sum::<f64>();
        let mut running_income = 0.0;
        let mut population_shares = Vec::with_capacity(incomes.len());
        let mut income_shares = Vec::with_capacity(incomes.len());

        for (index, income) in incomes.into_iter().enumerate() {
            running_income += f64::from(income);
            let cumulative_population =
                u32::try_from(index + 1).expect("test vector index fits u32");
            population_shares.push(f64::from(cumulative_population) / population);
            income_shares.push(running_income / total_income);
        }

        let gini = gini_coefficient(&population_shares, &income_shares);
        prop_assert!(gini >= -1e-12);
        prop_assert!(gini <= 1.0 + 1e-12);
    }

    #[test]
    fn hdi_and_sub_indices_are_always_bounded_in_unit_interval(
        life_expectancy in -20.0_f64..150.0,
        mean_schooling in -5.0_f64..30.0,
        expected_schooling in -5.0_f64..35.0,
        gni_per_capita in -1_000.0_f64..500_000.0,
    ) {
        let result = human_development_index(
            life_expectancy,
            mean_schooling,
            expected_schooling,
            gni_per_capita,
        );
        prop_assert!((0.0..=1.0).contains(&result.life_expectancy_index));
        prop_assert!((0.0..=1.0).contains(&result.education_index));
        prop_assert!((0.0..=1.0).contains(&result.income_index));
        prop_assert!((0.0..=1.0).contains(&result.hdi));
    }

    #[test]
    fn imd_decile_is_bounded_and_monotonic(
        total_areas in 1_u32..100_000,
        rank_a_raw in 0_u32..100_000,
        rank_b_raw in 0_u32..100_000,
    ) {
        let rank_a = (rank_a_raw % total_areas) + 1;
        let rank_b = (rank_b_raw % total_areas) + 1;
        let (low_rank, high_rank) = if rank_a <= rank_b {
            (rank_a, rank_b)
        } else {
            (rank_b, rank_a)
        };
        let low_decile = imd_decile(low_rank, total_areas);
        let high_decile = imd_decile(high_rank, total_areas);
        prop_assert!((1..=10).contains(&low_decile));
        prop_assert!((1..=10).contains(&high_decile));
        prop_assert!(low_decile <= high_decile);
    }

    #[test]
    fn irr_zeroes_npv_whenever_it_converges(
        outlay in 100.0_f64..10_000.0,
        repayment_factor in 0.2_f64..5.0,
    ) {
        let cash_flows = [-outlay, outlay * repayment_factor];
        let irr = internal_rate_of_return(&cash_flows, 1e-9, 200);
        if let Some(rate) = irr {
            let npv = cash_flows[0] + cash_flows[1] / (1.0 + rate);
            prop_assert!(npv.abs() < 1e-6);
            prop_assert!((rate - (repayment_factor - 1.0)).abs() < 1e-6);
        }
    }
}

#[test]
fn gini_equality_and_single_member_are_zero() {
    assert!(gini_coefficient(&[0.25, 0.5, 0.75, 1.0], &[0.25, 0.5, 0.75, 1.0]).abs() < 1e-12);
    assert!(gini_coefficient(&[1.0], &[1.0]).abs() < 1e-12);
}

#[test]
#[should_panic(expected = "same length")]
fn gini_rejects_mismatched_slices() {
    let _ = gini_coefficient(&[1.0], &[0.5, 1.0]);
}

#[test]
#[should_panic(expected = "must not be empty")]
fn gini_rejects_empty_slices() {
    let _ = gini_coefficient(&[], &[]);
}

#[test]
fn irr_handles_non_convergence_invalid_inputs_and_exact_recovery() {
    // No sign change / empty cash flows.
    assert_eq!(internal_rate_of_return(&[], 1e-9, 200), None);
    assert_eq!(internal_rate_of_return(&[100.0, 50.0], 1e-9, 200), None);
    assert_eq!(internal_rate_of_return(&[-100.0, -50.0], 1e-9, 200), None);

    // Invalid tolerance or non-finite cash flows.
    assert_eq!(internal_rate_of_return(&[-100.0, 110.0], 0.0, 200), None);
    assert_eq!(internal_rate_of_return(&[-100.0, 110.0], -1e-6, 200), None);
    assert_eq!(
        internal_rate_of_return(&[-100.0, 110.0], f64::NAN, 200),
        None
    );
    assert_eq!(
        internal_rate_of_return(&[-100.0, 110.0], f64::INFINITY, 200),
        None
    );
    assert_eq!(internal_rate_of_return(&[f64::NAN, 110.0], 1e-9, 200), None);
    assert_eq!(
        internal_rate_of_return(&[-100.0, f64::INFINITY], 1e-9, 200),
        None
    );

    // Insufficient iteration budget must return `None`, never an unconverged midpoint.
    assert_eq!(internal_rate_of_return(&[-100.0, 110.0], 1e-9, 0), None);
    assert_eq!(internal_rate_of_return(&[-100.0, 110.0], 1e-9, 1), None);

    // Sufficient iteration budget accurately recovers 10%.
    let irr = internal_rate_of_return(&[-100.0, 110.0], 1e-9, 200).unwrap();
    assert!((irr - 0.10).abs() < 1e-9);
}

#[test]
fn hdi_caps_and_floors_every_dimension_per_undp_goalposts() {
    let at_max = human_development_index(85.0, 15.0, 18.0, 75_000.0);
    let double_income = human_development_index(85.0, 15.0, 18.0, 150_000.0);
    let all_above_max = human_development_index(95.0, 20.0, 24.0, 200_000.0);
    for result in [at_max, double_income, all_above_max] {
        assert!((result.life_expectancy_index - 1.0).abs() < 1e-12);
        assert!((result.education_index - 1.0).abs() < 1e-12);
        assert!((result.income_index - 1.0).abs() < 1e-12);
        assert!((result.hdi - 1.0).abs() < 1e-12);
    }

    // Expected schooling above 18 is capped before averaging with mean schooling.
    let capped_expected = human_development_index(85.0, 7.5, 25.0, 75_000.0);
    assert!((capped_expected.education_index - 0.75).abs() < 1e-12);

    // Below minimum goalposts floors each sub-index at 0.0 without NaN/infinity.
    let below_min = human_development_index(15.0, -2.0, -1.0, 50.0);
    assert!(below_min.life_expectancy_index.abs() < 1e-12);
    assert!(below_min.education_index.abs() < 1e-12);
    assert!(below_min.income_index.abs() < 1e-12);
    assert!(below_min.hdi.abs() < 1e-12);
}

#[test]
#[should_panic(expected = "same length")]
fn weighted_score_rejects_fewer_weights_in_all_profiles() {
    let _ = weighted_score(&[80.0, 60.0, 40.0], &[0.5, 0.5]);
}

#[test]
#[should_panic(expected = "same length")]
fn weighted_score_rejects_fewer_scores_in_all_profiles() {
    let _ = weighted_score(&[80.0, 60.0], &[0.3, 0.3, 0.4]);
}

#[test]
fn imd_decile_handles_exact_boundaries() {
    // Ranks at exact boundary multiples and f64-tricky denominators (like 6) stay in 1..=10.
    assert_eq!(imd_decile(1, 1), 10);
    assert_eq!(imd_decile(1, 10), 1);
    assert_eq!(imd_decile(10, 10), 10);
    assert_eq!(imd_decile(6, 6), 10);
    assert_eq!(imd_decile(3_284, 32_844), 1);
    assert_eq!(imd_decile(3_285, 32_844), 2);
    assert_eq!(imd_decile(32_844, 32_844), 10);
}

#[test]
#[should_panic(expected = "total_areas must be greater than zero")]
fn imd_decile_rejects_zero_total_areas() {
    let _ = imd_decile(1, 0);
}

#[test]
#[should_panic(expected = "rank must be in 1..=total_areas")]
fn imd_decile_rejects_zero_rank() {
    let _ = imd_decile(0, 100);
}

#[test]
#[should_panic(expected = "rank must be in 1..=total_areas")]
fn imd_decile_rejects_rank_exceeding_total_areas() {
    let _ = imd_decile(101, 100);
}

#[test]
fn blended_cost_per_transaction_avoids_u32_cohort_sum_overflow() {
    // Cohort sizes summing beyond u32::MAX (5_000_000_000 > 4_294_967_295) must not wrap in
    // release builds.
    let blended = blended_cost_per_transaction(
        3_000_000_000,
        Money::from_decimal(dec!(10.00), iso::USD),
        2_000_000_000,
        Money::from_decimal(dec!(5.00), iso::USD),
    );
    assert_eq!(*blended.amount(), dec!(8.00));

    let symmetric_max = blended_cost_per_transaction(
        u32::MAX,
        Money::from_decimal(dec!(4.00), iso::USD),
        u32::MAX,
        Money::from_decimal(dec!(2.00), iso::USD),
    );
    assert_eq!(*symmetric_max.amount(), dec!(3.00));
}

#[test]
#[should_panic(expected = "division by zero")]
fn blended_cost_per_transaction_rejects_empty_cohorts() {
    let _ = blended_cost_per_transaction(
        0,
        Money::from_decimal(dec!(10.00), iso::USD),
        0,
        Money::from_decimal(dec!(5.00), iso::USD),
    );
}

#[test]
#[should_panic(expected = "working currency")]
fn money_ratio_rejects_mixed_currencies() {
    let _ = money_ratio(
        Money::from_decimal(dec!(100), iso::USD),
        Money::from_decimal(dec!(50), iso::GBP),
    );
}

#[test]
#[should_panic(expected = "multiplication overflow")]
fn bespoke_reporting_relationships_panics_on_overflow() {
    let _ = bespoke_reporting_relationships(u32::MAX, 2);
}

#[test]
#[should_panic(expected = "addition overflow")]
fn standardized_reporting_mappings_panics_on_overflow() {
    let _ = standardized_reporting_mappings(u32::MAX, 1);
}

#[test]
#[should_panic(expected = "total_population must be greater than zero")]
fn mpi_headcount_ratio_rejects_zero_population() {
    let _ = mpi_headcount_ratio(10, 0);
}

#[test]
#[should_panic(expected = "arithmetic_mean must not be zero")]
fn atkinson_inequality_measure_rejects_zero_mean() {
    let _ = atkinson_inequality_measure(0.5, 0.0);
}

#[test]
#[should_panic(expected = "hdi must not be zero")]
fn ihdi_loss_percentage_rejects_zero_hdi() {
    let _ = ihdi_loss_percentage(0.0, 0.0);
}

#[test]
#[should_panic(expected = "total_cohort must be greater than zero")]
fn assumption_hold_rate_rejects_zero_cohort() {
    let _ = assumption_hold_rate(0, 0);
}

#[test]
#[should_panic(expected = "total_observations must be greater than zero")]
fn kpi_percentage_rejects_zero_observations() {
    let _ = kpi_percentage(0, 0);
}

#[test]
#[should_panic(expected = "base_index must not be zero")]
fn productivity_growth_rejects_zero_base_index() {
    let _ = productivity_growth_percentage_points(100.0, 100.0, 0.0);
}

#[test]
#[should_panic(expected = "total_respondents must be greater than zero")]
fn net_satisfaction_rejects_zero_respondents() {
    let _ = net_satisfaction(0, 0, 0);
}

#[test]
#[should_panic(expected = "total_respondents must be greater than zero")]
fn net_promoter_score_rejects_zero_respondents() {
    let _ = net_promoter_score(0, 0, 0);
}

#[test]
#[should_panic(expected = "throughput_per_period must be greater than zero")]
fn cycle_time_rejects_zero_throughput() {
    let _ = cycle_time(100, 0);
}

#[test]
#[should_panic(expected = "total_cycle_time_days must not be zero")]
fn flow_efficiency_rejects_zero_cycle_days() {
    let _ = flow_efficiency(6.0, 0.0, 8.0);
}

#[test]
#[should_panic(expected = "working_hours_per_day must not be zero")]
fn flow_efficiency_rejects_zero_working_hours() {
    let _ = flow_efficiency(6.0, 10.0, 0.0);
}

#[test]
#[should_panic(expected = "benefits_forecast must not be zero")]
fn realization_rate_rejects_zero_forecast() {
    let _ = realization_rate(100.0, 0.0);
}

#[test]
#[should_panic(expected = "Division by zero")]
fn annuity_factor_rejects_zero_rate() {
    let _ = annuity_factor(Decimal::ZERO, 10);
}

#[test]
#[should_panic(expected = "division by zero")]
fn cost_effectiveness_ratio_rejects_zero_outcomes() {
    let _ = cost_effectiveness_ratio(Money::from_decimal(dec!(1000), iso::USD), 0);
}

#[test]
#[should_panic(expected = "division by zero")]
fn icer_rejects_equal_outcomes() {
    let _ = incremental_cost_effectiveness_ratio(
        Money::from_decimal(dec!(1000), iso::USD),
        50,
        Money::from_decimal(dec!(500), iso::USD),
        50,
    );
}

#[test]
#[should_panic(expected = "division by zero")]
fn real_value_rejects_zero_current_index() {
    let _ = real_value(
        Money::from_decimal(dec!(1000), iso::USD),
        dec!(100),
        Decimal::ZERO,
    );
}

#[test]
#[should_panic(expected = "division by zero")]
fn vsl_rejects_zero_risk_change() {
    let _ = value_of_statistical_life(Money::from_decimal(dec!(210), iso::USD), 0.0);
}

#[test]
#[should_panic(expected = "division by zero")]
fn cost_per_outcome_rejects_zero_beneficiaries() {
    let _ = cost_per_outcome(Money::from_decimal(dec!(1000), iso::USD), 0);
}

#[test]
#[should_panic(expected = "division by zero")]
fn cost_per_beneficiary_rejects_zero_people() {
    let _ = cost_per_beneficiary(Money::from_decimal(dec!(1000), iso::USD), 0);
}

#[test]
#[should_panic(expected = "attempt to divide by zero")]
fn fte_released_rejects_zero_band() {
    let _ = fte_released(1_000, 0);
}

#[test]
fn donor_roi_returns_non_finite_for_zero_gift() {
    assert!(
        donor_return_on_investment(10.0, 0.0, Money::from_decimal(dec!(0), iso::USD)).is_infinite()
    );
    assert!(donor_return_on_investment(0.0, 0.0, Money::from_decimal(dec!(0), iso::USD)).is_nan());
}

#[test]
fn qualitative_models_check_each_gate_independently() {
    let all_five = FiveCaseModel {
        strategic_case: true,
        economic_case: true,
        commercial_case: true,
        financial_case: true,
        management_case: true,
    };
    assert!(all_five.proceeds());
    assert!(
        !FiveCaseModel {
            strategic_case: false,
            ..all_five
        }
        .proceeds()
    );
    assert!(
        !FiveCaseModel {
            economic_case: false,
            ..all_five
        }
        .proceeds()
    );
    assert!(
        !FiveCaseModel {
            commercial_case: false,
            ..all_five
        }
        .proceeds()
    );
    assert!(
        !FiveCaseModel {
            financial_case: false,
            ..all_five
        }
        .proceeds()
    );
    assert!(
        !FiveCaseModel {
            management_case: false,
            ..all_five
        }
        .proceeds()
    );

    let empty_model = LogicModel::default();
    assert!(!empty_model.stops_at_outputs());

    assert!(
        ServiceAssessment {
            points_met: 15,
            total_points: 14
        }
        .passes()
    );

    let scorecard = PublicValueScorecard {
        mission_outcome_rate: Percentage::from_percent(64.0),
        mission_outcome_target: Percentage::from_percent(65.0),
        stewardship_cost_per_episode: Money::from_decimal(dec!(1_850), iso::USD),
        stewardship_budgeted_cost_per_episode: Money::from_decimal(dec!(2_000), iso::USD),
        process_staff_vacancy_rate: Percentage::from_percent(10.0),
        process_caseload: 20,
        process_safe_caseload_ceiling: 25,
    };
    assert!(!scorecard.looks_like_a_success_on_headline_numbers());
    assert!(!scorecard.has_hidden_staffing_risk(Percentage::from_percent(10.0)));

    let base_legitimacy = LegitimacyTriangulation {
        trust_index: Percentage::from_percent(58.0),
        trust_index_prior: Percentage::from_percent(64.0),
        upheld_complaints_per_1000: 4.2,
        upheld_complaints_per_1000_prior: 3.1,
        ombudsman_uphold_rate: Percentage::from_percent(61.0),
        ombudsman_uphold_rate_prior: Percentage::from_percent(48.0),
    };
    assert!(base_legitimacy.converging_negative_signal());
    assert!(
        !LegitimacyTriangulation {
            upheld_complaints_per_1000: 3.1,
            ..base_legitimacy
        }
        .converging_negative_signal()
    );
    assert!(
        !LegitimacyTriangulation {
            ombudsman_uphold_rate: Percentage::from_percent(48.0),
            ..base_legitimacy
        }
        .converging_negative_signal()
    );
}

#[test]
fn every_combined_diagnosis_is_reachable() {
    assert_eq!(diagnose(false, true), CombinedDiagnosis::TheoryFailure);
    assert_eq!(
        diagnose(false, false),
        CombinedDiagnosis::ImplementationFailure
    );
    assert_eq!(
        diagnose(true, true),
        CombinedDiagnosis::ReplicateWithConfidence
    );
    assert_eq!(diagnose(true, false), CombinedDiagnosis::InvestigateFurther);
}

#[test]
fn technical_debt_ratio_handles_exact_boundaries() {
    let remediation = Money::from_decimal(Decimal::from(5), iso::USD);
    let redevelopment = Money::from_decimal(Decimal::from(100), iso::USD);
    assert!((technical_debt_ratio(remediation, redevelopment).as_percent() - 5.0).abs() < 1e-12);
}

#[test]
fn demo_binary_prints_its_worked_example() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_public-value"))
        .output()
        .expect("demo binary runs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Cost per outcome: $714.29"));
    assert!(stdout.contains("Social return on investment: 1.44:1"));
    assert!(stdout.contains("Human Development Index:"));
    assert!(stdout.contains("Net public value: $250,000.00"));
    assert!(stdout.contains("Cost of delay: $10,000.00/week"));
    assert!(stdout.contains("Net Promoter Score: 42"));
    assert_eq!(output.stderr, Vec::<u8>::new());

    let help = std::process::Command::new(env!("CARGO_BIN_EXE_public-value"))
        .arg("--help")
        .output()
        .expect("demo help runs");
    assert!(help.status.success());
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("Usage: public-value [--help]")
    );
}
