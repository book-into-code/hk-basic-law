use hk_basic_law::rules::*;

fn votes(present: u32, yes: u32) -> Division {
    Division::new(present, yes).unwrap()
}

#[test]
fn integer_thresholds_cover_rounding_and_extremes() {
    for total in (1..=5000).chain([u32::MAX - 1, u32::MAX]) {
        let required = u64::from(two_thirds(total));
        assert!(3 * required >= 2 * u64::from(total));
        assert!(3 * (required - 1) < 2 * u64::from(total));
        let required = u64::from(majority(total));
        assert!(2 * required > u64::from(total));
        assert!(2 * (required - 1) <= u64::from(total));
    }
}

#[test]
fn identical_ballots_can_produce_opposite_results() {
    let (a, b) = (votes(40, 30), votes(50, 20));
    assert!(
        ordinary_vote(OrdinaryMotion::GovernmentBill, a, b)
            .unwrap()
            .passed()
    );
    assert!(
        !ordinary_vote(OrdinaryMotion::MemberProposal, a, b)
            .unwrap()
            .passed()
    );
}

#[test]
fn ordinary_votes_match_independent_formula_at_every_attendance_level() {
    for a in 0..=40 {
        for b in 0..=50 {
            for ay in [0, a / 2, (a / 2 + 1).min(a), a] {
                for by in [0, b / 2, (b / 2 + 1).min(b), b] {
                    let check = |motion| {
                        ordinary_vote(motion, votes(a, ay), votes(b, by))
                            .unwrap()
                            .passed()
                    };
                    assert_eq!(
                        check(OrdinaryMotion::GovernmentBill),
                        a + b >= 45 && (ay + by) * 2 > a + b
                    );
                    assert_eq!(
                        check(OrdinaryMotion::MemberProposal),
                        a + b >= 45 && 2 * ay > a && 2 * by > b
                    );
                }
            }
        }
    }
}

#[test]
fn exact_half_is_not_a_majority_and_abstentions_count_in_base() {
    let check = |a, b| {
        ordinary_vote(OrdinaryMotion::GovernmentBill, a, b)
            .unwrap()
            .passed()
    };
    assert!(!check(votes(40, 30), votes(50, 15)));
    assert!(check(votes(40, 30), votes(50, 16)));
    assert!(!check(votes(40, 40), votes(4, 4)));
    assert!(check(votes(40, 21), votes(5, 2)));
    assert!(!check(votes(40, 21), votes(5, 1)));
}

#[test]
fn impossible_vote_counts_are_errors_not_losing_votes() {
    assert!(Division::new(40, 41).is_err());
    assert!(ordinary_vote(OrdinaryMotion::MemberProposal, votes(41, 0), votes(2, 0)).is_err());
    assert!(ordinary_vote(OrdinaryMotion::GovernmentBill, votes(0, 0), votes(51, 2)).is_err());
    assert!(special_vote(SpecialMotion::Reconsideration, votes(91, 60)).is_err());
}

#[test]
fn special_votes_use_the_correct_denominator_for_all_counts() {
    for present in 0..=90 {
        for yes in 0..=present {
            let check = |motion| special_vote(motion, votes(present, yes)).unwrap().passed();
            assert_eq!(
                check(SpecialMotion::Reconsideration),
                present >= 45 && yes >= 60
            );
            assert_eq!(
                check(SpecialMotion::RemovalOrCensure),
                present >= 45 && 3 * yes >= 2 * present
            );
        }
    }
}

#[test]
fn impeachment_requires_both_numeric_thresholds() {
    assert!(impeachment(23, votes(60, 60)).unwrap().passed());
    assert!(!impeachment(22, votes(90, 90)).unwrap().passed());
    assert!(!impeachment(90, votes(90, 59)).unwrap().passed());
    assert!(impeachment(91, votes(90, 60)).is_err());
}

#[test]
fn local_amendment_requires_three_independent_consents() {
    assert!(amendment(36, 24, 60, true).unwrap().passed());
    assert!(!amendment(37, 24, 60, true).unwrap().passed());
    assert!(amendment(37, 25, 60, true).unwrap().passed());
    assert!(!amendment(36, 36, 59, true).unwrap().passed());
    assert!(!amendment(36, 36, 90, false).unwrap().passed());
    assert!(amendment(0, 0, 90, true).is_err());
    assert!(amendment(36, 37, 90, true).is_err());
    assert!(amendment(36, 35, 91, true).is_err());
}
