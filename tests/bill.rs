use hk_basic_law::rules::{
    Division,
    bill::{Bill, Event::*, Stage, disputed_bill},
};

#[test]
fn initial_signature_and_publication_do_not_use_the_reconsideration_deadline() {
    let mut bill = Bill::passed(false);
    assert_eq!(
        bill.apply(SignAndPublish {
            within_one_month: false
        })
        .unwrap(),
        Stage::SignedAndPublished
    );
    assert!(bill.apply(RefuseAgain).is_err());
}

#[test]
fn invalid_steps_leave_the_state_intact() {
    let mut bill = Bill::passed(false);
    let vote = |yes| Repass(Division::new(90, yes).unwrap());
    assert!(bill.apply(vote(90)).is_err());
    assert!(
        bill.apply(Return {
            within_three_months: false,
            adverse_to_public_interest: true
        })
        .is_err()
    );
    assert!(
        bill.apply(Return {
            within_three_months: true,
            adverse_to_public_interest: false
        })
        .is_err()
    );
    assert_eq!(bill.stage(), Stage::Passed);
    bill.apply(Return {
        within_three_months: true,
        adverse_to_public_interest: true,
    })
    .unwrap();
    assert!(bill.apply(vote(59)).is_err());
    assert_eq!(bill.stage(), Stage::Returned);
    bill.apply(vote(60)).unwrap();
    assert!(
        bill.apply(SignAndPublish {
            within_one_month: false
        })
        .is_err()
    );
    assert!(
        bill.apply(Dissolve {
            refuses_signature: true,
            no_agreement_after_consultation: true,
            executive_council_consulted: false
        })
        .is_err()
    );
    assert_eq!(bill.stage(), Stage::Repassed);
    bill.apply(Dissolve {
        refuses_signature: true,
        no_agreement_after_consultation: true,
        executive_council_consulted: true,
    })
    .unwrap();
    assert_eq!(bill.stage(), Stage::Dissolved);
    assert!(
        bill.apply(Reelect {
            within_three_months: false
        })
        .is_err()
    );
    assert!(bill.apply(vote(90)).is_err());
    assert_eq!(bill.stage(), Stage::Dissolved);
    bill.apply(Reelect {
        within_three_months: true,
    })
    .unwrap();
    bill.apply(vote(60)).unwrap();
    assert_eq!(bill.apply(RefuseAgain).unwrap(), Stage::ResignationRequired);
    assert!(bill.apply(RefuseAgain).is_err());
}

#[test]
fn no_second_dissolution_in_the_same_term() {
    let mut bill = Bill::passed(true);
    bill.apply(Return {
        within_three_months: true,
        adverse_to_public_interest: true,
    })
    .unwrap();
    bill.apply(Repass(Division::new(60, 60).unwrap())).unwrap();
    assert!(
        bill.apply(Dissolve {
            refuses_signature: true,
            no_agreement_after_consultation: true,
            executive_council_consulted: true
        })
        .is_err()
    );
    assert_eq!(bill.stage(), Stage::Repassed);
}

#[test]
fn article_52_branch_needs_both_votes_and_another_refusal() {
    for a in [59, 60, 90] {
        for b in [59, 60, 90] {
            for refusal in [false, true] {
                assert_eq!(
                    disputed_bill(a, b, refusal).unwrap().passed(),
                    a >= 60 && b >= 60 && refusal
                );
            }
        }
    }
    assert!(disputed_bill(0, 91, true).is_err());
}
