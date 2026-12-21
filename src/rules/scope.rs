//! 各项前提由外部确认，尤其不能把程序性检查当作裁判或行政批准。
//! 「未触发」只表示当前输入没有满足这一条所列的全部前提。

use super::{Check, Report};

/// 第 8、160 条。分开处理设立时不承接、其后发现抵触、后来修法三种情形。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LegacyLaw {
    pub declared_incompatible_at_handover: bool,
    pub subsequently_amended: bool,
    pub incompatibility_later_found: bool,
}

impl LegacyLaw {
    /// 仅追踪原有版本的承接，不判断某一现行版本的效力。
    pub fn retention(self) -> Report {
        let mut checks = vec![Check::fact(
            "成立时未被全国人大常委会宣布抵触",
            !self.declared_incompatible_at_handover,
        )];
        let no = if self.declared_incompatible_at_handover {
            "不属成立时承接的原有法律"
        } else if self.subsequently_amended {
            checks.push(Check::fact("原条款未经本地立法修改", false));
            "原条款已被修改，须查阅修改后的版本"
        } else {
            checks.push(Check::fact("原条款未经本地立法修改", true));
            checks.push(Check::fact(
                "其后未发现与基本法抵触",
                !self.incompatibility_later_found,
            ));
            "其后发现抵触，可依程序修改或停止生效"
        };
        Report::assess(checks, "符合承接和保留原条款的所列条件", no)
    }
}

/// 第 17 条。判断程序前提，与行政长官发回未签法案的第 49 条分开。
pub fn return_local_law(consulted: bool, central_scope: bool, found_inconsistent: bool) -> Report {
    Report::assess(
        vec![
            Check::fact("已征询基本法委员会", consulted),
            Check::fact("涉及本条规定的中央事务或关系条款", central_scope),
            Check::fact("全国人大常委会认为不符合有关条款", found_inconsistent),
        ],
        "具备本条列出的发回前提，发回时不作修改",
        "本条发回前提未齐备",
    )
}

/// 第 22 条第二款。仅适用于该款列举的设立主体。
pub fn mainland_office(local_consent: bool, central_approval: bool) -> Report {
    Report::assess(
        vec![
            Check::fact("已获特区政府同意", local_consent),
            Check::fact("已获中央人民政府批准", central_approval),
        ],
        "两项同意及批准条件均具备",
        "尚缺所需同意或批准",
    )
}

/// 第 30 条。将法定需要作为整体输入，不解释具体事由。
pub fn communications_exception(
    specified_need: bool,
    competent_authority: bool,
    legal_process: bool,
) -> Report {
    Report::assess(
        vec![
            Check::fact("有本条所列的特定需要", specified_need),
            Check::fact("由有关机关进行", competent_authority),
            Check::fact("依法律程序检查", legal_process),
        ],
        "本条列出的例外前提齐备",
        "不能依这组条件确认例外",
    )
}

/// 第 142 条第四款。条件具备也只意味着政府有选择的空间。
pub fn new_profession(social_need: bool, consulted: bool) -> Report {
    Report::assess(
        vec![
            Check::fact("基于社会发展需要", social_need),
            Check::fact("已咨询有关方面", consulted),
        ],
        "具备考虑承认新专业或专业团体的条件",
        "本款列出的条件未齐备",
    )
}

/// 第 154 条第一款。仅区分特区护照的两项明示身份条件。
pub fn passport(chinese_citizen: bool, holds_permanent_id: bool) -> Report {
    Report::assess(
        vec![
            Check::fact("中国公民", chinese_citizen),
            Check::fact("持香港永久性居民身份证", holds_permanent_id),
        ],
        "符合本条列明的两项护照身份条件",
        "未同时满足本条列明的两项护照身份条件",
    )
}

/// 第 160 条第二款，限原有文件、证件、契约及权利义务。
pub fn continuity(valid_under_former_law: bool, compatible: bool) -> Report {
    Report::assess(
        vec![
            Check::fact("在香港原有法律下有效", valid_under_former_law),
            Check::fact("不抵触基本法", compatible),
        ],
        "符合本款所列延续条件",
        "不能据本款确认延续",
    )
}
