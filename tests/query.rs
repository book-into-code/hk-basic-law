use hk_basic_law::{Actor, Clause, ClauseQuery, Kind, all, article, book::CHAPTERS};

fn check(scope: &impl ClauseQuery, rows: &[&Clause]) {
    assert!(scope.clauses().eq(rows.iter().copied()));
    for &actor in Actor::ALL {
        let matching = rows.iter().copied().filter(|c| c.actor == actor);
        assert!(scope.for_actor(actor).eq(matching.clone()));
        assert!(
            scope
                .rights_of(actor)
                .eq(matching.filter(|c| c.kind == Kind::权利))
        );
    }
}

#[test]
fn queries_keep_source_order_for_every_provision_and_chapter() {
    for law in all() {
        check(law, &law.clauses.iter().collect::<Vec<_>>());
    }
    for chapter in &CHAPTERS {
        let rows: Vec<_> = chapter.articles.iter().flat_map(|p| p.clauses).collect();
        check(chapter, &rows);
    }
}

#[test]
fn rights_filter_uses_the_editorial_kind_and_the_requested_actor() {
    let law = article(27).unwrap();
    assert_eq!(law.rights_of(Actor::香港居民).count(), 3);
    assert_eq!(law.rights_of(Actor::永久性居民).count(), 0);
    let next = article(28).unwrap();
    assert_eq!(next.for_actor(Actor::香港居民).count(), 1);
    assert_eq!(next.rights_of(Actor::香港居民).count(), 0);
    assert_eq!(next.for_actor(Actor::任何人).count(), 2);
}
