//! 命令行与网页共用这些参数定义和调用入口。布尔参数只接受 0 或 1。
//! 业务层函数保留具名类型，只有界面边界使用整数数组。

use super::*;
use crate::Id::{self, Annex, Article as A};

#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub label: &'static str,
    pub initial: u32,
    pub max: u32,
    pub boolean: bool,
}

const fn count(label: &'static str, initial: u32, max: u32) -> Field {
    Field {
        label,
        initial,
        max,
        boolean: false,
    }
}
const fn flag(label: &'static str, initial: bool) -> Field {
    Field {
        label,
        initial: initial as u32,
        max: 1,
        boolean: true,
    }
}

#[derive(Debug)]
pub struct Scenario {
    pub id: &'static str,
    pub title: &'static str,
    pub sources: &'static [Id],
    pub note: &'static str,
    pub fields: &'static [Field],
    evaluate: fn(&[u32]) -> Evaluation,
}

impl Scenario {
    pub fn defaults(&self) -> Vec<u32> {
        self.fields.iter().map(|v| v.initial).collect()
    }
    pub fn run(&self, input: &[u32]) -> Evaluation {
        if input.len() != self.fields.len() {
            return Err(InputError(format!(
                "{}需要 {} 个参数，收到 {} 个",
                self.title,
                self.fields.len(),
                input.len()
            )));
        }
        for (field, &value) in self.fields.iter().zip(input) {
            if value > field.max {
                return Err(InputError(format!(
                    "{}的范围为 0 至 {}",
                    field.label, field.max
                )));
            }
        }
        (self.evaluate)(input)
    }
}

pub fn scenario(id: &str) -> Option<&'static Scenario> {
    SCENARIOS.iter().find(|s| s.id == id || s.title == id)
}

pub fn for_provision(id: Id) -> impl Iterator<Item = &'static Scenario> {
    SCENARIOS.iter().filter(move |s| s.sources.contains(&id))
}

// 数组解构与字段列表由同一组参数产生，避免在两处手排输入顺序。
macro_rules! scenario {
    ($name:literal, $title:literal, [$($src:expr),+], $note:literal,
     [$($param:ident: $field:expr),+ $(,)?] => $body:expr) => {
        Scenario {
            id: $name, title: $title, sources: &[$($src),+], note: $note,
            fields: &[$($field),+],
            evaluate: |values| {
                let &[$($param),+] = values else { unreachable!("参数数量已核对") };
                $body
            },
        }
    }
}

macro_rules! ordinary {
    ($id:literal, $title:literal, $motion:ident, $note:literal) => {
        scenario!($id, $title, [A(75), Annex(2), A(68)], $note,
            [ap: count("选举委员会组出席", 40, COMMITTEE_SEATS),
             ay: count("选举委员会组赞成", 30, COMMITTEE_SEATS),
             bp: count("功能团体及直选出席", 50, FUNCTIONAL_SEATS + DIRECT_SEATS),
             by: count("功能团体及直选赞成", 20, FUNCTIONAL_SEATS + DIRECT_SEATS)]
             => ordinary_vote(OrdinaryMotion::$motion, Division::new(ap, ay)?, Division::new(bp, by)?))
    }
}

macro_rules! office {
    ($id:literal, $title:literal, $office:ident, $note:literal) => {
        scenario!($id, $title, [A(Office::$office.article()), A(24)], $note,
            [age: count("年龄（周岁）", 40, u32::MAX),
             years: count("连续通常居港年数", 20, u32::MAX),
             permanent: flag("香港永久性居民", true),
             citizen: flag("中国公民", true),
             abroad: flag("在外国有居留权", false)]
             => Office::$office.screen(Profile {age, ordinary_residence_years: years,
                    permanent_resident: permanent == 1, chinese_citizen: citizen == 1,
                    foreign_right_of_abode: abroad == 1 }))
    }
}

pub static SCENARIOS: &[Scenario] = &[
    ordinary!(
        "government",
        "政府法案表决",
        GovernmentBill,
        "政府提出的法案按出席会议的全体议员合计。第一组由选举委员会选举产生，第二组由功能团体选举和分区直接选举产生。弃权者也计入出席人数。特别表决另计。"
    ),
    ordinary!(
        "member",
        "议员个人提案表决",
        MemberProposal,
        "议员个人提出的议案、法案和对政府法案的修正案，须分别获得选举委员会选举产生的议员和功能团体选举、分区直接选举产生的议员两部分出席者各过半数赞成。弃权者也计入出席人数。"
    ),
    scenario!("repass", "重议原案", [A(49), A(52), A(75), Annex(2)],
        "全体按附件二的 90 席计算。原案达到票数后，还须按第 49、50 条处理。",
        [present: count("出席人数", 90, SEATS), yes: count("赞成票", 60, SEATS)]
        => special_vote(SpecialMotion::Reconsideration, Division::new(present, yes)?)),
    scenario!("censure", "解除职务或谴责", [A(79), A(75), Annex(2)],
        "限第 79 条第六、七项的表决数字。定罪、刑期、行为及宣告等另行核对。",
        [present: count("出席人数", 61, SEATS), yes: count("赞成票", 41, SEATS)]
        => special_vote(SpecialMotion::RemovalOrCensure, Division::new(present, yes)?)),
    scenario!("impeach", "弹劾案的两道票数要求", [A(73), A(75), Annex(2)],
        "分阶段核对联合动议和最终票数。调查动议、委员会报告、证据及中央决定均需另行核对。",
        [signatures: count("联合动议人数", 23, SEATS), present: count("最后表决出席", 90, SEATS),
         yes: count("最后表决赞成", 60, SEATS)]
        => impeachment(signatures, Division::new(present, yes)?)),
    scenario!("draft", "议员提出法律草案", [A(74)],
        "草案是否涉及各项事项由使用者给定。书面同意只处理政府政策这一项。",
        [spending: flag("涉及公共开支", false), structure: flag("涉及政治体制", false),
         operation: flag("涉及政府运作", false), policy: flag("涉及政府政策", true),
         consent: flag("已获行政长官书面同意", false)]
        => Ok(MemberBill { public_expenditure: spending == 1, political_structure: structure == 1,
            government_operation: operation == 1, government_policy: policy == 1,
            written_consent: consent == 1 }.screen())),
    scenario!("dissolve", "拒签后的解散条件", [A(49), A(50), A(56), A(70)],
        "限原案重议再通过后的拒签路径。即使条件齐备，行政长官仍须作出选择。",
        [refusal: flag("拒绝签署重议后通过的原案", true), unresolved: flag("经协商仍未达成一致", true),
         consulted: flag("已征询行政会议意见", true), previous: flag("本任期内已解散过立法会", false)]
        => Ok(bill::dissolution(refusal == 1, unresolved == 1, consulted == 1, previous == 1))),
    scenario!("dispute", "两届立法会重议同一原案", [A(49), A(50), A(52), A(70), A(76)],
        "假设均为全员出席，法案因两次拒签而在协商、征询后依法解散及重选。只核对第 52 条第二项路径。",
        [before: count("原立法会重议赞成", 60, SEATS), after: count("重选后原案赞成", 60, SEATS),
         refusal: flag("重选后通过仍拒签", true)]
        => bill::disputed_bill(before, after, refusal == 1)),
    office!(
        "chief",
        "行政长官个人条件",
        ChiefExecutive,
        "只核对第 44 条列明的个人条件。提名、资格审查、选举和任命另有规定。"
    ),
    office!(
        "president",
        "立法会主席个人条件",
        LegcoPresident,
        "假设已是立法会议员。还需由议员互选产生。"
    ),
    office!(
        "official",
        "主要官员个人条件",
        PrincipalOfficial,
        "年龄仅用于核对年数是否合理，本条没有设置四十周岁门槛。任免程序另行处理。"
    ),
    scenario!("term", "行政长官连续任期", [A(46), A(53)],
        "每届五年，可连任一次。只计紧接之前的完整任期，不计算缺位补任或非连续任期。",
        [prior: count("此前连续完整任期数", 1, 2)] => Ok(consecutive_terms(prior))),
    scenario!("acting", "行政长官临时代理", [A(53), A(60)],
    "短期不能履职或职位空缺时按顺序代理。缺位后产生新行政长官的六个月时限另行适用。",
    [a: flag("政务司长可代理", false), b: flag("财政司长可代理", true), c: flag("律政司长可代理", true)]
    => {
        let officer = acting_officer([a == 1, b == 1, c == 1]);
        let name = match officer {
            Some(ActingOfficer::ChiefSecretary) => "政务司长",
            Some(ActingOfficer::FinancialSecretary) => "财政司长",
            Some(ActingOfficer::JusticeSecretary) => "律政司长",
            None => "三人均不可代理",
        };
        Ok(Report::assess(vec![Check::new("顺位首位可代理者", officer.is_some(), name)],
            name, "本条所列顺序未能确定代理人"))
    }),
    scenario!("nominate", "行政长官提名", [Annex(1), A(45)],
        "按五个界别依次填入不重复的有效提名人数。每位选委只可提名一人，资格审查另计。",
        [a: count("第一界别", 128, SECTOR_SIZE), b: count("第二界别", 15, SECTOR_SIZE),
         c: count("第三界别", 15, SECTOR_SIZE), d: count("第四界别", 15, SECTOR_SIZE),
         e: count("第五界别", 15, SECTOR_SIZE)] => chief_nomination([a,b,c,d,e])),
    scenario!("ballot", "行政长官选举票数", [Annex(1), A(45), A(15)],
        "选举委员会委员每人一票，门槛为超过 750 票。票数不足以取代资格确认和中央任命。",
        [votes: count("候选人得票", 751, COMMITTEE_SIZE)] => chief_ballot(votes)),
    scenario!("committee", "选举委员会界别提名议员", [Annex(2), A(68)],
        "只核对选举委员会选举产生的议员候选人所获提名的数量和分布，假设均为有效且不重复的提名。",
        [a: count("第一界别", 2, SECTOR_SIZE), b: count("第二界别", 2, SECTOR_SIZE),
         c: count("第三界别", 2, SECTOR_SIZE), d: count("第四界别", 2, SECTOR_SIZE),
         e: count("第五界别", 2, SECTOR_SIZE)] => legco_nomination([a,b,c,d,e], Constituency::Committee)),
    scenario!("functional", "功能团体议员提名", [Annex(2), A(68)],
        "本界别选民和选举委员会五个界别的有效提名分别核对。候选资格及选民资格另计。",
        [n: count("本界别选民", 10, u32::MAX), a: count("选委第一界别", 2, SECTOR_SIZE),
         b: count("选委第二界别", 2, SECTOR_SIZE), c: count("选委第三界别", 2, SECTOR_SIZE),
         d: count("选委第四界别", 2, SECTOR_SIZE), e: count("选委第五界别", 2, SECTOR_SIZE)]
         => legco_nomination([a,b,c,d,e], Constituency::Functional { local_voters: n })),
    scenario!("district", "分区直接选举议员提名", [Annex(2), A(68)],
        "选区选民和选举委员会五个界别的有效提名分别核对。候选资格及选民资格另计。",
        [n: count("本区选民", 100, u32::MAX), a: count("选委第一界别", 2, SECTOR_SIZE),
         b: count("选委第二界别", 2, SECTOR_SIZE), c: count("选委第三界别", 2, SECTOR_SIZE),
         d: count("选委第四界别", 2, SECTOR_SIZE), e: count("选委第五界别", 2, SECTOR_SIZE)]
         => legco_nomination([a,b,c,d,e], Constituency::Geographical { local_voters: n })),
    scenario!("quota", "议员身份比例", [A(67), Annex(2)],
        "以 90 席及全员均为香港永久性居民为前提。两类相交者只计一次。",
        [a: count("非中国籍人数", 12, SEATS), b: count("在外国有居留权人数", 10, SEATS),
         both: count("两者兼具人数", 4, SEATS)] => composition(a,b,both)),
    scenario!("tribunal", "审议庭人数", [A(89), A(90)],
        "只核对本地法官人数，不判断是否有免职事由、任命主体或其他程序是否妥当。",
        [chief: flag("涉及终审法院首席法官", true), judges: count("本地法官数", 5, u32::MAX)]
        => Ok(tribunal(chief == 1, judges))),
    scenario!("reserve", "港币发行准备金", [A(111)],
        "同一币值单位，按足额覆盖演算。发行安排、法定权限及计算口径须另行核对。",
        [issue: count("发行额", 1000, u32::MAX), reserves: count("准备金", 1000, u32::MAX)]
        => backing(issue, reserves)),
    scenario!("rent", "特定契约年租", [A(121), A(122)],
        "假定已确认适用第 121 条，且无第 122 条等其他情形。输入整港元，结果精确到港仙。不判断契约资格。",
        [value: count("应课差饷租值（港元）", 120000, u32::MAX)] => Ok(rent_report(value))),
    scenario!("refer", "终局判决前提请解释", [A(158), A(82)],
        "仅演示第 158 条第三款的三个前提。由使用者提供判断，不分析具体案件。",
        [need: flag("审案需解释条款", true), central: flag("涉及中央管理事务或中央与特区关系", true),
         impact: flag("解释影响判决", true)] => Ok(interpretation_referral(need==1, central==1, impact==1))),
    scenario!("amend", "特区提出修改议案", [A(159), A(21), Annex(2)],
        "港区代表总数为示例输入。达到三个门槛仅涉及特区提案，仍须经代表团提出、委员会研究及全国人大等后续程序。",
        [total: count("港区全国人大代表总数", 36, u32::MAX), delegates: count("代表同意数", 24, u32::MAX),
         yes: count("全体议员中同意数", 60, SEATS), chief: flag("行政长官同意", true)]
        => amendment(total, delegates, yes, chief == 1)),
    scenario!("legacy", "原有法律的承接", [A(8), A(160)],
        "对一项原有法律分别核对成立时的承接及其后原条款的保留。其后发现抵触仍须按规定程序处理。",
        [excluded: flag("成立时全国人大常委会已宣布抵触", false),
         amended: flag("该条款后来已被本地立法修改", false),
         found: flag("后来发现与基本法抵触", true)]
        => Ok(LegacyLaw { declared_incompatible_at_handover: excluded==1,
              subsequently_amended: amended==1, incompatibility_later_found: found==1 }.retention())),
    scenario!("return", "全国人大常委会发回法律", [A(17)],
        "核对第 17 条发回已制定法律的前提。备案不影响生效。若实际发回，法律即时失效，原则上不溯及既往。",
        [consulted: flag("已征询基本法委员会", true), scope: flag("涉及中央管理事务或中央与特区关系条款", true),
         inconsistent: flag("全国人大常委会认为不符合有关条款", true)]
        => Ok(return_local_law(consulted==1, scope==1, inconsistent==1))),
    scenario!("office", "在港设立机构", [A(22)],
        "仅限中央各部门及各省、自治区、直辖市在香港设立机构的程序条件。",
        [local: flag("特区政府同意", true), central: flag("中央人民政府批准", false)]
        => Ok(mainland_office(local==1, central==1))),
    scenario!("privacy", "通讯保障的例外条件", [A(30), A(39)],
        "法定需要指本条有关公共安全和追查刑事犯罪的规定。需要、机关权限和程序均由使用者给定，不据此判断具体行为是否合法。",
        [need: flag("符合第 30 条列明的特定需要", true),
         authority: flag("由有关机关进行", true), legal: flag("依照法律程序", false)]
        => Ok(communications_exception(need==1, authority==1, legal==1))),
    scenario!("lease", "土地契约日期范围", [A(121), A(120), A(122)],
    "日期以八位数字 YYYYMMDD 输入。这一步只核对第 121 条的类型和日期。第 122 条、其他法例及实际租金另行核对。",
    [date: count("批出或续期日", 19850527, 99991231), expiry: count("届满日", 20470630, 99991231),
     renewal: flag("此次为续期而非新批", false), right: flag("续期前原有续期权", false)]
    => {
        let event = match (renewal, right) {
            (0, 0) => LeaseEvent::Grant,
            (1, 0) => LeaseEvent::RenewalWithoutOriginalRight,
            (1, 1) => LeaseEvent::RenewalWithOriginalRight,
            _ => return Err(InputError("只有续期时才核对原有续期权".into())),
        };
        lease_window(event, Date::yyyymmdd(date)?, Date::yyyymmdd(expiry)?)
    }),
    scenario!("profession", "承认新的专业", [A(142)],
        "只核对政府可考虑承认新专业或专业团体的前提，不能据此推定已获承认或某人可执业。",
        [need: flag("有社会发展需要", true), consulted: flag("已经咨询有关方面", true)]
        => Ok(new_profession(need==1, consulted==1))),
    scenario!("passport", "特区护照的身份条件", [A(154), A(24)],
        "只核对第 154 条列出的两项身份事实。实际申请受其他法例及要求约束，其他旅行证件亦另行处理。",
        [citizen: flag("中国公民", true), identity: flag("持香港永久性居民身份证", true)]
        => Ok(passport(citizen==1, identity==1))),
    scenario!("continuity", "既有文件与权利义务", [A(160)],
        "仅限原有文件、证件、契约和权利义务。输入为已经另行确认的事实，不自行判断抵触与否。",
        [valid: flag("在香港原有法律下有效", true), compatible: flag("与基本法不抵触", true)]
        => Ok(continuity(valid==1, compatible==1))),
];
