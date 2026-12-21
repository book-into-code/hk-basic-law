//! 第 121 条中的日期和契约类型。所有日期以公历日比较，避免时区和浮点换算。
use super::{Check, Evaluation, InputError, Report};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(u32);

impl Date {
    pub fn yyyymmdd(value: u32) -> Result<Self, InputError> {
        let (year, month, day) = (value / 10000, value / 100 % 100, value % 100);
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let last = match month {
            2 if leap => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => 0,
        };
        if !(1000..=9999).contains(&year) || !(1..=last).contains(&day) {
            return Err(InputError(format!(
                "{value} 不是有效的八位公历日期，例如 19970630"
            )));
        }
        Ok(Self(value))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseEvent {
    Grant,
    RenewalWithoutOriginalRight,
    RenewalWithOriginalRight,
}

/// 只核对日期窗和批出或续期的类型，农村土地、后来的法例或实际应缴额均另行处理。
pub fn lease_window(event: LeaseEvent, grant_or_renewal: Date, expiry: Date) -> Evaluation {
    if expiry < grant_or_renewal {
        return Err(InputError("届满日不能早于批出或续期日".into()));
    }
    let checks = vec![
        Check::fact(
            "批出或原无续期权而获续期",
            event != LeaseEvent::RenewalWithOriginalRight,
        ),
        Check::fact(
            "批出或续期日在 1985-05-27 至 1997-06-30 内",
            (Date(19850527)..=Date(19970630)).contains(&grant_or_renewal),
        ),
        Check::fact(
            "届满日晚于 1997-06-30 且不晚于 2047-06-30",
            expiry > Date(19970630) && expiry <= Date(20470630),
        ),
    ];
    Ok(Report::assess(
        checks,
        "符合第 121 条列出的类型与日期区间",
        "不在这组类型或日期区间内",
    ))
}
