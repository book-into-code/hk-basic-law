use hk_basic_law::{
    Actor, Id, Kind, all, article,
    book::{CHAPTERS, chinese},
    find, reference, search,
};
use std::collections::HashSet;

#[test]
fn nine_chapters_partition_one_to_160() {
    let ends = [11, 23, 42, 104, 135, 149, 157, 159, 160];
    let mut expected = 1;
    for (i, ch) in CHAPTERS.iter().enumerate() {
        assert_eq!(ch.number as usize, i + 1);
        for p in ch.articles {
            assert_eq!(p.id, Id::Article(expected));
            assert_eq!(p.chapter().unwrap().number, ch.number);
            assert_eq!(p.section().is_some(), (43..=135).contains(&expected));
            assert_eq!(article(expected).unwrap().title, p.title);
            assert_eq!(p.page(), format!("chapter{}", i + 1));
            expected += 1;
        }
        assert_eq!(expected - 1, ends[i]);
    }
    assert!(article(0).is_none());
    assert!(article(161).is_none());
    assert!(find(Id::Annex(0)).is_none());
    assert!(find(Id::Annex(4)).is_none());
}

#[test]
fn all_entries_and_references_are_valid() {
    let items: Vec<_> = all().collect();
    assert_eq!(items.len(), 164);
    assert_eq!(items[0].id, Id::Preamble);
    assert_eq!(items[161].clauses.len(), 12);
    assert_eq!(items[162].clauses.len(), 9);
    for p in &items {
        assert_eq!(p.id.to_string().parse(), Ok(p.id));
        assert!(!p.title.is_empty() && !p.clauses.is_empty() && !p.links.is_empty());
        assert_eq!(p.rust.matches(" => ").count(), p.clauses.len());
        assert!(
            p.source()
                .starts_with("https://www.basiclaw.gov.hk/sc/basiclaw/")
        );
        for c in p.clauses {
            assert!(!c.text.trim().is_empty());
            assert!(p.rust.contains(c.text));
        }
        let mut seen = HashSet::new();
        for &link in p.links {
            assert!(seen.insert(link), "{} duplicate {link}", p.id);
            assert_ne!(link, p.id);
            assert!(find(link).unwrap().related().any(|x| x.id == p.id));
        }
    }
}

#[test]
fn chinese_numbering_round_trips_and_rejects_typographical_errors() {
    for n in 1..=160 {
        let id = Id::Article(n);
        assert_eq!(format!("第{}条", chinese(n)).parse(), Ok(id));
        assert_eq!(n.to_string().parse(), Ok(id));
    }
    assert_eq!("第一百〇九條".parse(), Ok(Id::Article(109)));
    assert_eq!("附件三".parse(), Ok(Id::Annex(3)));
    for bad in [
        "",
        " ",
        "0",
        "161",
        "-1",
        "一百一",
        "第〇条",
        "一零五",
        "十七七",
        "附录一",
        "附件4",
        "1;2",
    ] {
        assert!(bad.parse::<Id>().is_err(), "{bad}");
    }
}

#[test]
fn keyword_search_can_combine_actor_kind_and_topic() {
    let ids = |s| search(s).map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(ids("第二十七条"), [Id::Article(27)]);
    assert_eq!(ids("通讯 秘密"), [Id::Article(30)]);
    assert!(ids("香港居民 权利 罢工").contains(&Id::Article(27)));
    assert!(
        article(27)
            .unwrap()
            .clauses
            .iter()
            .all(|c| c.actor == Actor::香港居民 && c.kind == Kind::权利)
    );
    assert!(ids("非现实用词zzx3").is_empty());
}

#[test]
fn extract_whole_chapter_or_fail_closed() {
    let p = article(160).unwrap();
    let doc = r#"<!-- Content Begin --><h2>第一百六十条</h2><p>甲</p>
        <ol><li>乙</li><li>丙</li></ol><!-- 内容 --><p>丁</p>
        <div class="nav-btn-wrap clearfix"><a>末尾导航</a></div><!-- Content End -->"#;
    assert_eq!(
        reference::parse_page(p, doc).unwrap()[&p.id],
        "甲\n（一）乙\n（二）丙\n丁"
    );
    for bad in [
        doc.replace("第一百六十条", "第一条"),
        doc.replace("</h2>", "</h2><h2>第二条</h2>"),
        doc.replace("<!-- Content End -->", ""),
        doc.replace("甲", "<script>bad</script>"),
    ] {
        assert!(reference::parse_page(p, &bad).is_err());
    }
}

#[test]
fn edition_has_no_orphaned_vocabulary() {
    for actor in Actor::ALL {
        assert!(
            all().flat_map(|p| p.clauses).any(|c| c.actor == *actor),
            "{actor:?}"
        );
    }
    for kind in Kind::ALL {
        assert!(
            all().flat_map(|p| p.clauses).any(|c| c.kind == *kind),
            "{kind:?}"
        );
    }
}
