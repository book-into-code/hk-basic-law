//! 一本可以按条号、主体、规范性质和主题关系查询的基本法。
//! 文中的标题与关联属于编辑索引，并非官方条题或穷尽的相互引用。

use std::{fmt, str::FromStr};

/// 目录键。正文、序言和附件分属不同的编号空间。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Id {
    Preamble,
    Article(u8),
    Annex(u8),
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Preamble => write!(f, "序言"),
            Self::Article(n) => write!(f, "第{n}条"),
            Self::Annex(n) => write!(f, "附件{}", chinese(n)),
        }
    }
}

/// 条号最多三位。只生成规范写法，避免把错误的中文数词静默地转成另一个条号。
pub fn chinese(n: u8) -> String {
    const DIGITS: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    let digit = |v: u8| DIGITS[v as usize];
    let (hundreds, tens, ones) = (n / 100, n / 10 % 10, n % 10);
    if n < 10 {
        return digit(n).into();
    }
    let mut out = String::new();
    if hundreds != 0 {
        out.push_str(digit(hundreds));
        out.push('百');
        if tens == 0 && ones != 0 {
            out.push('零');
        }
    }
    if tens != 0 {
        if tens != 1 || hundreds != 0 {
            out.push_str(digit(tens));
        }
        out.push('十');
    }
    if ones != 0 {
        out.push_str(digit(ones));
    }
    out
}

pub fn number(input: &str, limit: u8) -> Option<u8> {
    if input.bytes().all(|c| c.is_ascii_digit()) {
        input.parse().ok().filter(|n| (1..=limit).contains(n))
    } else {
        (1..=limit)
            .find(|&n| chinese(n) == input || (n > 100 && chinese(n).replace('零', "〇") == input))
    }
}

impl FromStr for Id {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if matches!(s, "序言" | "preamble") {
            return Ok(Self::Preamble);
        }
        if let Some(n) = s.strip_prefix("附件").or_else(|| s.strip_prefix("annex")) {
            return number(n, 3).map(Self::Annex).ok_or("附件编号应为一至三");
        }
        let s = s.strip_prefix('第').unwrap_or(s);
        let s = s.strip_suffix(['条', '條']).unwrap_or(s);
        number(s, 160)
            .map(Self::Article)
            .ok_or("请输入第 1 至 160 条、序言或附件一至三")
    }
}

macro_rules! vocabulary {
    ($(#[$meta:meta])* $name:ident { $($word:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        pub enum $name { $($word),+ }
        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$word),+];
            pub const fn label(self) -> &'static str {
                match self { $(Self::$word => stringify!($word)),+ }
            }
        }
    };
}

vocabulary! {
    /// 规范涉及的主体。这里使用简称，例如「特区政府」指香港特别行政区政府。
    Actor {
        国家, 全国人大, 全国人大常委会, 国务院, 中央人民政府, 外交部, 驻军,
        中央部门及各省级地区, 基本法委员会, 香港特区, 特区政府, 行政长官, 行政会议,
        主要官员, 律政司, 廉政公署, 审计署, 立法会, 立法会议员, 立法会主席,
        法院, 终审法院, 法官, 司法人员, 区域组织, 公务人员, 公职人员, 选举委员会,
        资审会, 香港居民, 永久性居民, 非永久性居民, 中国籍居民, 在港其他人,
        任何人, 新界原居民, 劳工, 个人及团体, 教育机构, 宗教组织, 社会团体,
        学生, 专业人士, 企业, 承租人, 航运企业, 航空公司, 外国机构, 外国, 本法,
    }
}
vocabulary! {
    /// 「条件」涵盖前提或资格，并不表示满足这些条件就一定取得法律地位。
    Kind { 地位, 权利, 保障, 职权, 义务, 许可, 禁止, 条件, 程序, 例外, 政策, 期限, 沿革 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clause {
    pub actor: Actor,
    pub kind: Kind,
    pub text: &'static str,
}

#[derive(Debug)]
#[non_exhaustive]
pub struct Provision {
    pub id: Id,
    pub title: &'static str,
    pub clauses: &'static [Clause],
    /// 明文引用及主题相关的延伸阅读。只列出本模型主动标注的方向。
    pub links: &'static [Id],
    /// 与数据来自同一次宏展开，可直接对照 Rust 写法。
    pub rust: &'static str,
    /// 用于精确链接到本条宏调用的开头。
    pub file: &'static str,
    pub line: u32,
}

#[derive(Debug)]
pub struct Chapter {
    pub number: u8,
    pub title: &'static str,
    pub articles: &'static [Provision],
}

macro_rules! key {
    (序言) => {
        Id::Preamble
    };
    (附件一) => {
        Id::Annex(1)
    };
    (附件二) => {
        Id::Annex(2)
    };
    (附件三) => {
        Id::Annex(3)
    };
    ($n:literal) => {
        Id::Article($n)
    };
}

// 每次只写一份规范。改动主体或规范类型时，编译器会核对相应的枚举。
macro_rules! 条文 {
    ($id:tt, $title:literal, [$($to:tt),* $(,)?],
     $($who:ident => $kind:ident($body:literal)),+ $(,)?) => {
        Provision {
            id: key!($id),
            file: file!(),
            line: line!(),
            title: $title,
            clauses: &[$(Clause { actor: Actor::$who, kind: Kind::$kind, text: $body }),+],
            links: &[$(key!($to)),*],
            rust: concat!(
                "条文!(", stringify!($id), ", ", stringify!($title), ", [",
                stringify!($($to),*), "],\n",
                $("    ", stringify!($who), " => ", stringify!($kind), "(",
                  stringify!($body), "),\n",)+
                ")"
            ),
        }
    };
}

mod amendment;
mod annexes;
mod central;
mod economy;
mod external;
mod general;
mod government;
mod query;
mod rights;
mod society;
mod supplementary;

pub use annexes::{ANNEXES, PREAMBLE};
pub use query::ClauseQuery;

pub static CHAPTERS: [Chapter; 9] = [
    Chapter {
        number: 1,
        title: "总则",
        articles: general::ARTICLES,
    },
    Chapter {
        number: 2,
        title: "中央和香港特别行政区的关系",
        articles: central::ARTICLES,
    },
    Chapter {
        number: 3,
        title: "居民的基本权利和义务",
        articles: rights::ARTICLES,
    },
    Chapter {
        number: 4,
        title: "政治体制",
        articles: government::ARTICLES,
    },
    Chapter {
        number: 5,
        title: "经济",
        articles: economy::ARTICLES,
    },
    Chapter {
        number: 6,
        title: "教育、科学、文化、体育、宗教、劳工和社会服务",
        articles: society::ARTICLES,
    },
    Chapter {
        number: 7,
        title: "对外事务",
        articles: external::ARTICLES,
    },
    Chapter {
        number: 8,
        title: "本法的解释和修改",
        articles: amendment::ARTICLES,
    },
    Chapter {
        number: 9,
        title: "附则",
        articles: supplementary::ARTICLES,
    },
];

pub fn chapter_of(n: u8) -> Option<&'static Chapter> {
    CHAPTERS.iter().find(|ch| {
        let articles = ch.articles;
        articles[0].id <= Id::Article(n) && Id::Article(n) <= articles[articles.len() - 1].id
    })
}

pub fn article(n: u8) -> Option<&'static Provision> {
    let ch = chapter_of(n)?;
    let Id::Article(first) = ch.articles[0].id else {
        return None;
    };
    ch.articles.get(usize::from(n - first))
}

pub fn find(id: Id) -> Option<&'static Provision> {
    match id {
        Id::Preamble => Some(&PREAMBLE),
        Id::Article(n) => article(n),
        Id::Annex(n) => ANNEXES.get(usize::from(n.checked_sub(1)?)),
    }
}

pub fn all() -> impl Iterator<Item = &'static Provision> + Clone {
    std::iter::once(&PREAMBLE)
        .chain(CHAPTERS.iter().flat_map(|ch| ch.articles))
        .chain(ANNEXES.iter())
}

/// 多个关键词按「同时命中」查询，可以分布在同一条的不同规范中。
pub fn search(query: &str) -> impl Iterator<Item = &'static Provision> + '_ {
    let exact = query.parse::<Id>().ok();
    all().filter(move |p| {
        if let Some(id) = exact {
            return p.id == id;
        }
        query.split_whitespace().all(|term| {
            p.title.contains(term)
                || p.clauses.iter().any(|c| {
                    c.actor.label().contains(term)
                        || c.kind.label().contains(term)
                        || c.text.contains(term)
                })
        })
    })
}

impl Provision {
    pub fn chapter(&self) -> Option<&'static Chapter> {
        match self.id {
            Id::Article(n) => chapter_of(n),
            _ => None,
        }
    }

    /// 第四、五章另分节。
    pub fn section(&self) -> Option<&'static str> {
        let Id::Article(n) = self.id else { return None };
        Some(match n {
            43..=58 => "第一节　行政长官",
            59..=65 => "第二节　行政机关",
            66..=79 => "第三节　立法机关",
            80..=96 => "第四节　司法机关",
            97..=98 => "第五节　区域组织",
            99..=104 => "第六节　公务人员",
            105..=119 => "第一节　财政、金融、贸易和工商业",
            120..=123 => "第二节　土地契约",
            124..=127 => "第三节　航运",
            128..=135 => "第四节　民用航空",
            _ => return None,
        })
    }

    pub fn page(&self) -> String {
        match self.id {
            Id::Preamble => "preamble".into(),
            Id::Article(_) => format!("chapter{}", self.chapter().expect("有效条文").number),
            Id::Annex(n) => format!("annex{n}"),
        }
    }

    pub fn source(&self) -> String {
        format!(
            "https://www.basiclaw.gov.hk/sc/basiclaw/{}.html",
            self.page()
        )
    }

    pub fn related(&self) -> impl Iterator<Item = &'static Provision> + '_ {
        all().filter(move |p| self.links.contains(&p.id) || p.links.contains(&self.id))
    }
}
