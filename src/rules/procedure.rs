//! 其他可核对的程序和算术。实质事实均由调用者提供。
use super::{Check, Evaluation, InputError, Report};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberBill {
    pub public_expenditure: bool,
    pub political_structure: bool,
    pub government_operation: bool,
    pub government_policy: bool,
    pub written_consent: bool,
}

impl MemberBill {
    /// 第 74 条。书面同意只解决政策条件。
    pub fn screen(self) -> Report {
        let checks = vec![
            Check::fact("不涉及公共开支", !self.public_expenditure),
            Check::fact("不涉及政治体制", !self.political_structure),
            Check::fact("不涉及政府运作", !self.government_operation),
            Check::fact(
                "不涉及政府政策或已获书面同意",
                !self.government_policy || self.written_consent,
            ),
        ];
        Report::assess(checks, "符合本条列明的提出条件", "有提出条件未满足")
    }
}

/// 第 158 条第三款。对条款归类和是否影响判决不作推断。
pub fn interpretation_referral(
    needs_interpretation: bool,
    central_matter: bool,
    affects_judgment: bool,
) -> Report {
    Report::assess(
        vec![
            Check::fact("审案需要解释有关条款", needs_interpretation),
            Check::fact("属中央管理事务或中央与特区关系条款", central_matter),
            Check::fact("解释影响判决", affects_judgment),
        ],
        "触发终局判决前由终审法院提请解释的条件",
        "未同时满足本款列出的提请条件",
    )
}

/// 第 111 条，只比较同一币值单位的发行额与准备金，判断能否足额覆盖。
pub fn backing(issue: u32, reserves: u32) -> Evaluation {
    if issue == 0 {
        return Err(InputError("拟发行额应大于零".into()));
    }
    Ok(Report::assess(
        vec![Check::minimum("足额覆盖所需准备金", reserves, issue)],
        "准备金可覆盖全部发行额",
        "准备金不足以覆盖发行额",
    ))
}

/// 第 121 条。已经另行确定适用的契约，以整港元输入，返回港仙，不作取整。
pub const fn annual_rent_cents(rateable_value_hkd: u32) -> u64 {
    rateable_value_hkd as u64 * 3
}

pub fn rent_report(value: u32) -> Report {
    let cents = annual_rent_cents(value);
    let amount = format!("HK${}.{:02}", cents / 100, cents % 100);
    Report::assess(
        vec![Check::new(
            "应课差饷租值 × 3%",
            true,
            format!("HK${value} × 3% = {amount}"),
        )],
        &format!("年租示例为 {amount}"),
        "",
    )
}
