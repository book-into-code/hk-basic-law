//! 对第 49、50、52(二)、70、76 条的一条路径建模。
//!
//! 从立法会已通过一项普通法案开始，只追踪同一原案。预算案被否决是另一条路径。
//! 是否在法定月数以内、是否已履行协商等属于外部事实，不以 30 天代替一个月。
//!
//! ```
//! use hk_basic_law::rules::{Division, bill::{Bill, Event, Stage}};
//! let mut bill = Bill::passed(false);
//! bill.apply(Event::Return { within_three_months: true, adverse_to_public_interest: true })?;
//! bill.apply(Event::Repass(Division::new(89, 60)?))?;
//! assert_eq!(bill.stage(), Stage::Repassed);
//! bill.apply(Event::SignAndPublish { within_one_month: true })?;
//! assert_eq!(bill.stage(), Stage::SignedAndPublished);
//! # Ok::<(), hk_basic_law::rules::InputError>(())
//! ```

use super::{Check, Division, Evaluation, InputError, Report, SpecialMotion, special_vote};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Passed,
    Returned,
    Repassed,
    Dissolved,
    NewCouncil,
    RepassedAfterElection,
    SignedAndPublished,
    ResignationRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Return {
        within_three_months: bool,
        adverse_to_public_interest: bool,
    },
    Repass(Division),
    SignAndPublish {
        within_one_month: bool,
    },
    Dissolve {
        refuses_signature: bool,
        no_agreement_after_consultation: bool,
        executive_council_consulted: bool,
    },
    Reelect {
        within_three_months: bool,
    },
    RefuseAgain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bill {
    stage: Stage,
    dissolved_this_term: bool,
}

impl Bill {
    pub fn passed(dissolved_this_term: bool) -> Self {
        Self {
            stage: Stage::Passed,
            dissolved_this_term,
        }
    }

    pub fn stage(self) -> Stage {
        self.stage
    }

    /// 未满足前提时返回原因，并保持先前状态。未跟踪的分支不推导法律后果。
    pub fn apply(&mut self, event: Event) -> Result<Stage, InputError> {
        use Stage::*;
        let next = match (self.stage, event) {
            (
                Passed,
                Event::Return {
                    within_three_months,
                    adverse_to_public_interest,
                },
            ) => {
                if !within_three_months || !adverse_to_public_interest {
                    return Err(InputError(
                        "第49条要求三个月内，且行政长官认为法案不符特区整体利益".into(),
                    ));
                }
                Returned
            }
            (Returned | NewCouncil, Event::Repass(votes)) => {
                let report = special_vote(SpecialMotion::Reconsideration, votes)?;
                if !report.passed() {
                    return Err(InputError(
                        "原案未获全体议员三分之二多数，不进入再次通过阶段".into(),
                    ));
                }
                if self.stage == Returned {
                    Repassed
                } else {
                    RepassedAfterElection
                }
            }
            (
                Passed | Repassed | RepassedAfterElection,
                Event::SignAndPublish { within_one_month },
            ) => {
                if self.stage == Repassed && !within_one_month {
                    return Err(InputError("第49条按期签署公布路径要求一个月内完成".into()));
                }
                SignedAndPublished
            }
            (
                Repassed,
                Event::Dissolve {
                    refuses_signature,
                    no_agreement_after_consultation,
                    executive_council_consulted,
                },
            ) => {
                let report = dissolution(
                    refuses_signature,
                    no_agreement_after_consultation,
                    executive_council_consulted,
                    self.dissolved_this_term,
                );
                if !report.passed() {
                    return Err(InputError(report.summary));
                }
                self.dissolved_this_term = true;
                Dissolved
            }
            (
                Dissolved,
                Event::Reelect {
                    within_three_months,
                },
            ) => {
                if !within_three_months {
                    return Err(InputError("第70条的重选时限为三个月".into()));
                }
                NewCouncil
            }
            (RepassedAfterElection, Event::RefuseAgain) => ResignationRequired,
            _ => {
                return Err(InputError(
                    "当前阶段无法执行该步骤，或该路径不在模型范围内".into(),
                ));
            }
        };
        self.stage = next;
        Ok(next)
    }
}

/// 第 50 条的拒签分支。达到条件意味着行政长官可以选择解散，程序不替其决定。
pub fn dissolution(
    refusal: bool,
    no_agreement: bool,
    consulted: bool,
    previously_dissolved: bool,
) -> Report {
    Report::assess(
        vec![
            Check::fact("拒绝签署重议后再通过的原案", refusal),
            Check::fact("经协商仍无一致意见", no_agreement),
            Check::fact("已征询行政会议意见", consulted),
            Check::fact("本任期未解散过立法会", !previously_dissolved),
        ],
        "满足本分支列出的解散前提，可选择解散",
        "本分支的解散前提未齐备",
    )
}

/// 假设初次发回、拒签、协商、解散与重选程序均符合条文，仅改变两轮票数与最后是否拒签。
pub fn disputed_bill(before: u32, after: u32, refuses_again: bool) -> Evaluation {
    use super::SEATS;
    use Event::*;
    let old = Division::new(SEATS, before)?;
    let new = Division::new(SEATS, after)?;
    let mut bill = Bill::passed(false);
    let mut checks = vec![];
    bill.apply(Return {
        within_three_months: true,
        adverse_to_public_interest: true,
    })?;
    for (label, votes) in [("原立法会重议", old), ("重选后再表决", new)] {
        let check = Check::minimum(label, votes.yes(), super::two_thirds(SEATS));
        let enough = check.passed;
        checks.push(check);
        if !enough {
            break;
        }
        if bill.apply(Repass(votes))? == Stage::Repassed {
            bill.apply(Dissolve {
                refuses_signature: true,
                no_agreement_after_consultation: true,
                executive_council_consulted: true,
            })?;
            bill.apply(Reelect {
                within_three_months: true,
            })?;
        }
    }
    if bill.stage == Stage::RepassedAfterElection {
        checks.push(Check::fact("新一届通过后仍拒签", refuses_again));
        if refuses_again {
            bill.apply(RefuseAgain)?;
        }
    }
    Ok(Report::assess(
        checks,
        "触发第52条第二项的辞职条件",
        "未走到本项规定的辞职情形",
    ))
}
