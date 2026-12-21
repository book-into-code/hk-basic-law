//! 票数基准分别是全体、出席、各组出席。比例一律用整数算，避免浮点误差。
use super::{Check, Evaluation, InputError, Report};

pub const COMMITTEE_SEATS: u32 = 40;
pub const FUNCTIONAL_SEATS: u32 = 30;
pub const DIRECT_SEATS: u32 = 20;
pub const SEATS: u32 = COMMITTEE_SEATS + FUNCTIONAL_SEATS + DIRECT_SEATS;
pub const QUORUM: u32 = SEATS.div_ceil(2);

/// 三分之二多数的最低票数，向上取整。减去向下取整的三分之一以免乘法溢出。
pub const fn two_thirds(total: u32) -> u32 {
    total - total / 3
}

pub const fn majority(present: u32) -> u32 {
    present / 2 + 1
}

/// 一组出席及其中投赞成票的人数。其余出席者仍计入分母。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Division {
    present: u32,
    yes: u32,
}

impl Division {
    pub fn new(present: u32, yes: u32) -> Result<Self, InputError> {
        if yes > present {
            return Err(InputError(format!(
                "赞成票 {yes} 不得多于出席人数 {present}"
            )));
        }
        Ok(Self { present, yes })
    }

    pub fn present(self) -> u32 {
        self.present
    }
    pub fn yes(self) -> u32 {
        self.yes
    }

    fn validate(self, label: &str, capacity: u32) -> Result<(), InputError> {
        if self.present > capacity {
            return Err(InputError(format!("{label}的出席人数不能超过 {capacity}")));
        }
        Ok(())
    }
    fn threshold(self, label: &'static str, base: u32, required: u32) -> Check {
        Check::new(
            label,
            self.yes >= required,
            format!("赞成 {} / {base}，至少 {required} 票", self.yes),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrdinaryMotion {
    GovernmentBill,
    /// 议员个人提出的议案、法案或对政府法案的修正案。
    MemberProposal,
}

/// 第 68、75 条及附件二第七项。特别表决另行计算。
pub fn ordinary_vote(motion: OrdinaryMotion, committee: Division, others: Division) -> Evaluation {
    committee.validate("选举委员会组", COMMITTEE_SEATS)?;
    others.validate("功能团体及分区直选组", FUNCTIONAL_SEATS + DIRECT_SEATS)?;
    let present = committee.present + others.present;
    let mut checks = vec![Check::minimum("全体出席人数", present, QUORUM)];
    match motion {
        OrdinaryMotion::GovernmentBill => {
            let combined = Division::new(present, committee.yes + others.yes)?;
            checks.push(combined.threshold("全体出席者过半", present, majority(present)));
        }
        OrdinaryMotion::MemberProposal => {
            for (name, group) in [
                ("选举委员会组过半", committee),
                ("功能团体及分区直选组过半", others),
            ] {
                checks.push(group.threshold(name, group.present, majority(group.present)));
            }
        }
    }
    let no = if present < QUORUM {
        "未达法定开会人数"
    } else {
        "未达普通表决门槛"
    };
    Ok(Report::assess(checks, "达到普通表决门槛", no))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialMotion {
    /// 第 49、52 条。
    Reconsideration,
    /// 第 73 条第九项。
    Impeachment,
    /// 第 79 条第六、七项。
    RemovalOrCensure,
}

/// 特别表决先核对第 75 条法定人数，再根据事项选择基数。
pub fn special_vote(motion: SpecialMotion, votes: Division) -> Evaluation {
    votes.validate("立法会", SEATS)?;
    let (name, base) = match motion {
        SpecialMotion::Reconsideration | SpecialMotion::Impeachment => ("全体议员三分之二", SEATS),
        SpecialMotion::RemovalOrCensure => ("出席议员三分之二", votes.present),
    };
    let checks = vec![
        Check::minimum("出席人数", votes.present, QUORUM),
        votes.threshold(name, base, two_thirds(base)),
    ];
    Ok(Report::assess(
        checks,
        "达到特别表决票数",
        "未达特别表决门槛",
    ))
}

/// 第 73 条第九项。只检验提出弹劾案前的联合动议和末次表决数字。
pub fn impeachment(signatures: u32, votes: Division) -> Evaluation {
    if signatures > SEATS {
        return Err(InputError("联合动议人数超过全体议员数".into()));
    }
    let mut checks = special_vote(SpecialMotion::Impeachment, votes)?.checks;
    checks.insert(
        0,
        Check::minimum("联合动议达全体四分之一", signatures, SEATS.div_ceil(4)),
    );
    Ok(Report::assess(
        checks,
        "达到两阶段数字门槛",
        "未达两阶段数字门槛",
    ))
}

/// 第 159 条的特区提案路径。其他有权提出修改的机关不经过这三项本地同意。
pub fn amendment(
    delegates: u32,
    delegates_yes: u32,
    legco_yes: u32,
    executive: bool,
) -> Evaluation {
    if delegates == 0 || delegates_yes > delegates || legco_yes > SEATS {
        return Err(InputError(
            "代表总数须大于零，同意数不得超过各自全体人数".into(),
        ));
    }
    let checks = vec![
        Check::minimum("港区全国人大代表同意", delegates_yes, two_thirds(delegates)),
        Check::minimum("立法会全体议员同意", legco_yes, two_thirds(SEATS)),
        Check::fact("行政长官同意", executive),
    ];
    Ok(Report::assess(
        checks,
        "达到特区提案的三项同意门槛",
        "特区提案尚缺必要同意",
    ))
}
