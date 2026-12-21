use hk_basic_law::{
    find,
    rules::{scenarios::*, *},
};
use std::collections::HashSet;

#[test]
fn all_scenarios_are_runnable_and_fail_on_malformed_arguments() {
    let mut ids = HashSet::new();
    for s in SCENARIOS {
        assert!(ids.insert(s.id));
        assert!(s.sources.iter().all(|id| find(*id).is_some()));
        assert!(!s.sources.is_empty() && !s.note.is_empty());
        let input = s.defaults();
        let result = s.run(&input).unwrap();
        assert!(!result.checks.is_empty() && !result.summary.is_empty());
        assert!(s.run(&[]).is_err());
        assert!(s.run(&[0; 32]).is_err());
        for (i, field) in s.fields.iter().enumerate() {
            if field.max < u32::MAX {
                let mut bad = input.clone();
                bad[i] = field.max + 1;
                assert!(s.run(&bad).is_err());
            }
        }
        // Vary each value over its extremes. A coherent report or a domain error is OK.
        for i in 0..input.len() {
            for x in [0, 1, s.fields[i].max] {
                let mut sample = input.clone();
                sample[i] = x;
                let _ = s.run(&sample);
            }
        }
    }
}

#[test]
fn nomination_requires_both_188_and_15_in_each_sector() {
    assert!(chief_nomination([128, 15, 15, 15, 15]).unwrap().passed());
    assert!(!chief_nomination([127, 15, 15, 15, 15]).unwrap().passed());
    assert!(!chief_nomination([129, 14, 15, 15, 15]).unwrap().passed());
    assert!(chief_nomination([301, 15, 15, 15, 15]).is_err());
    assert!(chief_nomination([u32::MAX; 5]).is_err());
}

#[test]
fn chief_vote_requires_more_than_750() {
    assert!(!chief_ballot(750).unwrap().passed());
    assert!(chief_ballot(751).unwrap().passed());
    assert!(chief_ballot(1500).unwrap().passed());
    assert!(chief_ballot(1501).is_err());
}

#[test]
fn nomination_routes_have_distinct_bounds() {
    use Constituency::*;
    for route in [
        Committee,
        Functional { local_voters: 20 },
        Geographical { local_voters: 100 },
    ] {
        for n in [1, 2, 3, 4, 5] {
            assert_eq!(
                legco_nomination([n; 5], route).unwrap().passed(),
                (2..=4).contains(&n)
            );
        }
        assert!(!legco_nomination([1, 4, 4, 3, 2], route).unwrap().passed());
    }
    for n in [9, 10, 20, 21, 99, 100, 200, 201] {
        assert_eq!(
            legco_nomination([3; 5], Functional { local_voters: n })
                .unwrap()
                .passed(),
            (10..=20).contains(&n)
        );
        assert_eq!(
            legco_nomination([3; 5], Geographical { local_voters: n })
                .unwrap()
                .passed(),
            (100..=200).contains(&n)
        );
    }
}

#[test]
fn article_67_deduplicates_and_validates_the_union() {
    assert!(composition(12, 10, 4).unwrap().passed());
    assert!(!composition(12, 10, 3).unwrap().passed());
    assert!(composition(18, 18, 18).unwrap().passed());
    assert!(composition(1, 2, 2).is_err());
    assert!(composition(55, 55, 19).is_err());
    assert!(composition(u32::MAX, u32::MAX, 0).is_err());
}

#[test]
fn individual_office_requirements_are_distinct() {
    let p = Profile {
        age: 40,
        ordinary_residence_years: 20,
        permanent_resident: true,
        chinese_citizen: true,
        foreign_right_of_abode: false,
    };
    for role in [
        Office::ChiefExecutive,
        Office::LegcoPresident,
        Office::PrincipalOfficial,
        Office::ExecutiveCouncillor,
        Office::ChiefJudge,
    ] {
        assert!(role.screen(p).unwrap().passed());
        for changed in [
            Profile {
                permanent_resident: false,
                ..p
            },
            Profile {
                chinese_citizen: false,
                ..p
            },
            Profile {
                foreign_right_of_abode: true,
                ..p
            },
        ] {
            assert!(!role.screen(changed).unwrap().passed());
        }
        assert!(role.screen(Profile { age: 19, ..p }).is_err());
    }
    assert!(
        !Office::ChiefExecutive
            .screen(Profile { age: 39, ..p })
            .unwrap()
            .passed()
    );
    assert!(
        !Office::LegcoPresident
            .screen(Profile {
                ordinary_residence_years: 19,
                ..p
            })
            .unwrap()
            .passed()
    );
    assert!(
        Office::PrincipalOfficial
            .screen(Profile {
                age: 30,
                ordinary_residence_years: 15,
                ..p
            })
            .unwrap()
            .passed()
    );
    assert!(
        !Office::PrincipalOfficial
            .screen(Profile {
                ordinary_residence_years: 14,
                ..p
            })
            .unwrap()
            .passed()
    );
}

#[test]
fn terms_acting_order_and_tribunals() {
    assert!(consecutive_terms(1).passed());
    assert!(!consecutive_terms(2).passed());
    assert_eq!(legco_term_years(true), 2);
    assert_eq!(legco_term_years(false), 4);
    assert_eq!(
        acting_officer([true; 3]),
        Some(ActingOfficer::ChiefSecretary)
    );
    assert_eq!(
        acting_officer([false, true, true]),
        Some(ActingOfficer::FinancialSecretary)
    );
    assert_eq!(
        acting_officer([false, false, true]),
        Some(ActingOfficer::JusticeSecretary)
    );
    assert_eq!(acting_officer([false; 3]), None);
    assert!(tribunal(false, 3).passed());
    assert!(!tribunal(false, 2).passed());
    assert!(tribunal(true, 5).passed());
    assert!(!tribunal(true, 4).passed());
}

#[test]
fn government_consent_does_not_override_the_other_limits() {
    let draft = MemberBill {
        public_expenditure: false,
        political_structure: false,
        government_operation: false,
        government_policy: true,
        written_consent: true,
    };
    assert!(draft.screen().passed());
    assert!(
        !MemberBill {
            public_expenditure: true,
            ..draft
        }
        .screen()
        .passed()
    );
    assert!(
        !MemberBill {
            written_consent: false,
            ..draft
        }
        .screen()
        .passed()
    );
    assert!(
        MemberBill {
            government_policy: false,
            written_consent: false,
            ..draft
        }
        .screen()
        .passed()
    );
}

#[test]
fn cents_and_full_backing_are_exact() {
    assert_eq!(annual_rent_cents(1), 3);
    assert_eq!(annual_rent_cents(123_457), 370_371);
    assert_eq!(annual_rent_cents(u32::MAX), 12_884_901_885);
    assert!(!backing(1000, 999).unwrap().passed());
    assert!(backing(1000, 1000).unwrap().passed());
    assert!(backing(0, 1).is_err());
}

#[test]
fn referral_needs_all_three_facts() {
    for bits in 0..8 {
        assert_eq!(
            interpretation_referral(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0).passed(),
            bits == 7
        );
    }
}
