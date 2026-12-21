use hk_basic_law::{
    book::CHAPTERS,
    rules::{
        scenarios::{for_provision, scenario},
        *,
    },
};

#[test]
fn every_chapter_has_an_executable_example() {
    for ch in &CHAPTERS {
        assert!(
            ch.articles
                .iter()
                .any(|p| for_provision(p.id).next().is_some()),
            "{}",
            ch.title
        );
    }
}

#[test]
fn legacy_laws_and_documents_follow_separate_paths() {
    let initial = LegacyLaw::default();
    assert!(initial.retention().passed());
    assert!(
        LegacyLaw {
            declared_incompatible_at_handover: true,
            ..initial
        }
        .retention()
        .summary
        .contains("不属成立时")
    );
    assert!(
        LegacyLaw {
            subsequently_amended: true,
            ..initial
        }
        .retention()
        .summary
        .contains("修改后")
    );
    assert!(
        LegacyLaw {
            incompatibility_later_found: true,
            ..initial
        }
        .retention()
        .summary
        .contains("依程序")
    );
    assert!(continuity(true, true).passed());
    assert!(!continuity(true, false).passed());
}

#[test]
fn authority_needs_each_condition() {
    for i in 0..8 {
        let (a, b, c) = (i & 1 != 0, i & 2 != 0, i & 4 != 0);
        assert_eq!(return_local_law(a, b, c).passed(), i == 7);
        assert_eq!(communications_exception(a, b, c).passed(), i == 7);
        for response in [
            mainland_office(a, b),
            new_profession(a, b),
            passport(a, b),
            continuity(a, b),
        ] {
            assert_eq!(response.passed(), a && b);
        }
    }
}

#[test]
fn date_validation_does_not_accept_impossible_dates() {
    for date in [
        20230229,
        21000229,
        20471301,
        19850631,
        19850001,
        0,
        u32::MAX,
    ] {
        assert!(Date::yyyymmdd(date).is_err(), "{date}");
    }
    assert!(Date::yyyymmdd(20000229).is_ok());
    assert!(Date::yyyymmdd(20240229).is_ok());
}

#[test]
fn article_121_has_different_lower_bounds_for_grant_and_expiry() {
    let run = |grant, end| {
        lease_window(
            LeaseEvent::Grant,
            Date::yyyymmdd(grant).unwrap(),
            Date::yyyymmdd(end).unwrap(),
        )
    };
    assert!(run(19850527, 20470630).unwrap().passed());
    assert!(run(19970630, 19970701).unwrap().passed());
    assert!(!run(19850526, 20470630).unwrap().passed());
    assert!(!run(19970701, 20470630).unwrap().passed());
    assert!(!run(19850527, 19970630).unwrap().passed());
    assert!(!run(19850527, 20470701).unwrap().passed());
    assert!(run(19970630, 19970629).is_err());
}

#[test]
fn grant_and_renewal_are_not_interchangeable() {
    let run = |renewal, right| {
        scenario("lease")
            .unwrap()
            .run(&[19850527, 20470630, renewal, right])
    };
    assert!(run(0, 0).unwrap().passed());
    assert!(run(1, 0).unwrap().passed());
    assert!(!run(1, 1).unwrap().passed());
    assert!(run(0, 1).is_err());
}
