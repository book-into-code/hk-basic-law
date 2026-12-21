//! 明确可核对的条件。输入事实由调用者提供，任何通过结果都只限于列出的检查。
//!
//! ```
//! use hk_basic_law::rules::{Division, OrdinaryMotion, ordinary_vote};
//! let group_a = Division::new(40, 30)?;
//! let group_b = Division::new(50, 20)?;
//! assert!(ordinary_vote(OrdinaryMotion::GovernmentBill, group_a, group_b)?.passed());
//! assert!(!ordinary_vote(OrdinaryMotion::MemberProposal, group_a, group_b)?.passed());
//! # Ok::<(), hk_basic_law::rules::InputError>(())
//! ```

pub mod bill;
mod election;
mod lease;
mod office;
mod procedure;
pub mod scenarios;
mod scope;
mod voting;

pub use election::*;
pub use lease::*;
pub use office::*;
pub use procedure::*;
pub use scope::*;
pub use voting::*;

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputError(pub String);
impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for InputError {}

pub type Evaluation = Result<Report, InputError>;

/// 每一项展示计算依据，包括未达条件的项目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub label: &'static str,
    pub passed: bool,
    pub detail: String,
}

impl Check {
    fn new(label: &'static str, passed: bool, detail: impl Into<String>) -> Self {
        Self {
            label,
            passed,
            detail: detail.into(),
        }
    }
    fn fact(label: &'static str, satisfied: bool) -> Self {
        Self::new(label, satisfied, if satisfied { "是" } else { "否" })
    }
    fn minimum(label: &'static str, value: u32, threshold: u32) -> Self {
        Self::new(
            label,
            value >= threshold,
            format!("{value}，至少 {threshold}"),
        )
    }
    fn maximum(label: &'static str, value: u32, threshold: u32) -> Self {
        Self::new(
            label,
            value <= threshold,
            format!("{value}，至多 {threshold}"),
        )
    }
    fn range(label: &'static str, value: u32, low: u32, high: u32) -> Self {
        Self::new(
            label,
            (low..=high).contains(&value),
            format!("{value}，须在 {low} 至 {high} 之间"),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub checks: Vec<Check>,
    pub summary: String,
}

impl Report {
    fn assess(checks: Vec<Check>, yes: &str, no: &str) -> Self {
        assert!(!checks.is_empty());
        let summary = if checks.iter().all(|c| c.passed) {
            yes
        } else {
            no
        }
        .to_owned();
        Self { checks, summary }
    }

    /// 仅表示所列各项检查均满足。输入矛盾由 `InputError` 单独表示。
    pub fn passed(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.passed)
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}", self.summary)?;
        for step in &self.checks {
            let mark = if step.passed { "✓" } else { "×" };
            writeln!(f, "  {mark} {}　{}", step.label, step.detail)?;
        }
        Ok(())
    }
}
