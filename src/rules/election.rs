//! 附件一、二。人数均指互不重复且已有相应资格的提名人或投票人。
use super::{Check, Evaluation, InputError, Report, SEATS};

pub const SECTOR_SIZE: u32 = 300;
pub const SECTORS: usize = 5;
pub const COMMITTEE_SIZE: u32 = SECTOR_SIZE * SECTORS as u32;
pub type Nominations = [u32; SECTORS];

const NAMES: [&str; SECTORS] = ["第一界别", "第二界别", "第三界别", "第四界别", "第五界别"];

pub const fn committee_term_years() -> u32 {
    5
}

fn validate_sectors(sectors: Nominations) -> Result<u32, InputError> {
    for (label, count) in NAMES.into_iter().zip(sectors) {
        if count > SECTOR_SIZE {
            return Err(InputError(format!(
                "{label}提名人数超过该界别的 {SECTOR_SIZE} 席"
            )));
        }
    }
    Ok(sectors.into_iter().sum())
}

/// 附件一第六项。总数足够也不能补足某一界别的差额。
pub fn chief_nomination(sectors: Nominations) -> Evaluation {
    let total = validate_sectors(sectors)?;
    let mut checks = vec![Check::minimum("提名总数", total, 188)];
    for (name, count) in NAMES.into_iter().zip(sectors) {
        checks.push(Check::minimum(name, count, 15));
    }
    Ok(Report::assess(
        checks,
        "达到行政长官提名人数要求",
        "未达行政长官提名人数要求",
    ))
}

/// 附件一第七项以超过 750 票为界，与实到人数无关。
pub fn chief_ballot(votes: u32) -> Evaluation {
    if votes > COMMITTEE_SIZE {
        return Err(InputError("得票数超过选举委员会总人数".into()));
    }
    Ok(Report::assess(
        vec![Check::minimum("得票须超过 750", votes, 751)],
        "达到候任人票数门槛",
        "未达候任人票数门槛",
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Constituency {
    Committee,
    Functional { local_voters: u32 },
    Geographical { local_voters: u32 },
}

/// 附件二第二至四项。选委提名和本界别或选区的选民提名分开计量。
pub fn legco_nomination(sectors: Nominations, constituency: Constituency) -> Evaluation {
    let total = validate_sectors(sectors)?;
    let mut checks = vec![match constituency {
        Constituency::Committee => Check::range("选举委员会合计", total, 10, 20),
        Constituency::Functional { local_voters } => {
            Check::range("功能界别选民", local_voters, 10, 20)
        }
        Constituency::Geographical { local_voters } => {
            Check::range("选区选民", local_voters, 100, 200)
        }
    }];
    for (name, count) in NAMES.into_iter().zip(sectors) {
        checks.push(Check::range(name, count, 2, 4));
    }
    Ok(Report::assess(
        checks,
        "达到本途径的提名人数要求",
        "未达本途径的提名人数要求",
    ))
}

/// 第 67 条。人数按非中国籍和在外国有居留权两组的并集计算。
pub fn composition(non_chinese: u32, foreign_abode: u32, both: u32) -> Evaluation {
    if non_chinese > SEATS || foreign_abode > SEATS || both > non_chinese.min(foreign_abode) {
        return Err(InputError(
            "两类人数各不得超过总席位，重合人数不得大于任何一类".into(),
        ));
    }
    let distinct = non_chinese + foreign_abode - both;
    if distinct > SEATS {
        return Err(InputError("去重后的人数超过总席位".into()));
    }
    Ok(Report::assess(
        vec![Check::maximum("两类合计去重后", distinct, SEATS / 5)],
        "未超过全体的 20%",
        "超过全体的 20%",
    ))
}
