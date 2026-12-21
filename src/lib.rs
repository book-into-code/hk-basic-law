//! 香港基本法的教学模型。每条规范都能按主体和性质检索。数值规则只核对明确列出的条件。
//!
//! ```
//! use hk_basic_law::{article, Actor, ClauseQuery};
//! let a = article(27).unwrap();
//! assert_eq!(a.rights_of(Actor::香港居民).count(), 3);
//! let chapter = a.chapter().unwrap();
//! assert_eq!(chapter.rights_of(Actor::香港居民).count(), 12);
//! ```
#![cfg_attr(not(target_arch = "wasm32"), forbid(unsafe_code))]

pub mod book;
pub mod rules;

pub use book::{
    Actor, Chapter, Clause, ClauseQuery, Id, Kind, Provision, all, article, find, search,
};

/// 只说明本项目实现的范围。对个案作判断还需考虑其他法律、解释和事实。
pub const NOTICE: &str = "学习模型，条文为转述。计算仅核对列明条件，不构成法律意见。";

pub mod reference;

#[cfg(target_arch = "wasm32")]
mod web;
