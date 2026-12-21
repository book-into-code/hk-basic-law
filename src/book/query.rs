//! 共用条文与整章的查询，保留编排顺序和项目的分类。

use super::{Actor, Chapter, Clause, Kind, Provision};

/// 按主体和规范性质查找条目。权利只统计本书中标作 `Kind::权利` 的规范。
///
/// ```
/// use hk_basic_law::{article, Actor, ClauseQuery};
///
/// let law = article(27).unwrap();
/// let rights = law.rights_of(Actor::香港居民);
/// assert_eq!(rights.count(), 3);
/// ```
pub trait ClauseQuery {
    fn clauses(&self) -> impl Iterator<Item = &Clause>;

    fn for_actor(&self, actor: Actor) -> impl Iterator<Item = &Clause> {
        self.clauses().filter(move |c| c.actor == actor)
    }

    fn rights_of(&self, actor: Actor) -> impl Iterator<Item = &Clause> {
        self.for_actor(actor).filter(|c| c.kind == Kind::权利)
    }
}

impl ClauseQuery for Provision {
    fn clauses(&self) -> impl Iterator<Item = &Clause> {
        self.clauses.iter()
    }
}

impl ClauseQuery for Chapter {
    fn clauses(&self) -> impl Iterator<Item = &Clause> {
        self.articles.iter().flat_map(Provision::clauses)
    }
}
