//! 任职资格使用已确认的身份和连续通常居住年数，不能自行认定居留权。
use super::{Check, Evaluation, InputError, Report};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    /// 已满的周岁。
    pub age: u32,
    /// 已确认连续通常居住的完整年数。
    pub ordinary_residence_years: u32,
    pub permanent_resident: bool,
    pub chinese_citizen: bool,
    pub foreign_right_of_abode: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Office {
    ChiefExecutive,
    LegcoPresident,
    PrincipalOfficial,
    ExecutiveCouncillor,
    /// 终审法院或高等法院的首席法官，限第 90 条第一款的身份要求。
    ChiefJudge,
}

impl Office {
    pub const fn article(self) -> u8 {
        match self {
            Self::ChiefExecutive => 44,
            Self::LegcoPresident => 71,
            Self::PrincipalOfficial => 61,
            Self::ExecutiveCouncillor => 55,
            Self::ChiefJudge => 90,
        }
    }

    /// 只核对本条所列的年龄、居住年数及身份，不推导选举、提名、任命等结果。
    pub fn screen(self, p: Profile) -> Evaluation {
        if p.ordinary_residence_years > p.age {
            return Err(InputError("连续通常居港年数不应超过周岁".into()));
        }
        let mut checks = vec![
            Check::fact("香港永久性居民", p.permanent_resident),
            Check::fact("中国公民", p.chinese_citizen),
            Check::fact("在外国无居留权", !p.foreign_right_of_abode),
        ];
        match self {
            Self::ChiefExecutive | Self::LegcoPresident => {
                checks.push(Check::minimum("周岁", p.age, 40));
                checks.push(Check::minimum(
                    "连续通常居港年数",
                    p.ordinary_residence_years,
                    20,
                ));
            }
            Self::PrincipalOfficial => {
                checks.push(Check::minimum(
                    "连续通常居港年数",
                    p.ordinary_residence_years,
                    15,
                ));
            }
            Self::ExecutiveCouncillor | Self::ChiefJudge => {}
        }
        Ok(Report::assess(
            checks,
            "符合所列个人条件",
            "有个人条件未满足",
        ))
    }
}

pub const CHIEF_TERM_YEARS: u32 = 5;
pub const fn legco_term_years(first_term: bool) -> u32 {
    if first_term { 2 } else { 4 }
}

/// 第 46 条。连续的完整任期，不以一生任期总数计，也不处理缺位补任。
pub fn consecutive_terms(prior: u32) -> Report {
    Report::assess(
        vec![Check::maximum("紧接本届之前的连续完整任期", prior, 1)],
        "下一届未超出连任次数限制",
        "下一届将超出连任次数限制",
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActingOfficer {
    ChiefSecretary,
    FinancialSecretary,
    JusticeSecretary,
}

/// 第 53 条。三人均不能代理时，条文本身的序列不能给出下一位。
pub fn acting_officer(available: [bool; 3]) -> Option<ActingOfficer> {
    use ActingOfficer::*;
    [ChiefSecretary, FinancialSecretary, JusticeSecretary]
        .into_iter()
        .zip(available)
        .find_map(|(person, can_act)| can_act.then_some(person))
}

/// 第 89 条，仅核对审议庭的本地法官人数。
pub fn tribunal(chief_justice: bool, local_judges: u32) -> Report {
    let minimum = if chief_justice { 5 } else { 3 };
    Report::assess(
        vec![Check::minimum(
            "审议庭的本地法官人数",
            local_judges,
            minimum,
        )],
        "审议庭人数达到要求",
        "审议庭人数不足",
    )
}
