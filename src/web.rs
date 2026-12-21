//! 交互图谱和研读本共用的 WebAssembly 接口。导出的整数把长度放在高 32 位、地址放在低 32 位。
//! JS 在下一次调用前立刻把 UTF-8 复制出来。页面不会向 Rust 传递指针。
use crate::{
    Actor, Clause, ClauseQuery, Id, all,
    book::{CHAPTERS, chinese},
    reference::{NATIONAL_LAWS, instrument_ids, instrument_url},
    rules::{Evaluation, scenarios::SCENARIOS},
};
use std::{cell::RefCell, fmt::Write};

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn publish(text: String) -> u64 {
    OUTPUT.with(|slot| {
        let mut out = slot.borrow_mut();
        *out = text;
        ((out.len() as u64) << 32) | out.as_ptr() as u64
    })
}

fn quote(s: &str) -> String {
    let mut result = String::with_capacity(s.len() + 2);
    result.push('"');
    for c in s.chars() {
        match c {
            '"' => result.push_str("\\\""),
            '\\' => result.push_str("\\\\"),
            '\n' => result.push_str("\\n"),
            '\t' => result.push_str("\\t"),
            '\r' => result.push_str("\\r"),
            '\x00'..='\x1f' => write!(result, "\\u{:04x}", c as u32).unwrap(),
            _ => result.push(c),
        }
    }
    result.push('"');
    result
}

fn array(it: impl Iterator<Item = String>) -> String {
    format!("[{}]", it.collect::<Vec<_>>().join(","))
}

fn key(id: Id) -> u8 {
    match id {
        Id::Preamble => 0,
        Id::Article(n) => n,
        Id::Annex(n) => 160 + n,
    }
}

// SAFETY: 唯一导出名称，调用方无需持有内存。输出的有效期见模块文档。
#[unsafe(no_mangle)]
pub extern "C" fn catalogue() -> u64 {
    use crate::rules::{COMMITTEE_SEATS, DIRECT_SEATS, FUNCTIONAL_SEATS};
    let actors = array(Actor::ALL.iter().map(|actor| quote(actor.label())));
    let chapters = array(CHAPTERS.iter().map(|ch| quote(ch.title)));
    let entries = array(all().map(|p| {
        let id = key(p.id);
        let chapter = p.chapter().map_or(0, |c| c.number);
        let han = match p.id {
            Id::Article(n) => format!("第{}条", chinese(n)),
            _ => p.id.to_string(),
        };
        let clauses = array(p.clauses().map(|c|
            format!("[{},{},{}]", quote(c.actor.label()), quote(c.kind.label()), quote(c.text))));
        let related = array(p.related().map(|x| key(x.id).to_string()));
        let links = array(p.links.iter().map(|&id| key(id).to_string()));
        let instruments = array(instrument_ids(p.id).iter().map(|&n|
            format!("[{},{}]", n, quote(&instrument_url(n)))));
        format!(r#"{{"id":{id},"label":{},"han":{},"title":{},"chapter":{chapter},"section":{},"clauses":{clauses},"rust":{},"related":{related},"links":{links},"file":{},"line":{},"url":{},"instruments":{instruments}}}"#,
            quote(&p.id.to_string()), quote(&han), quote(p.title), quote(p.section().unwrap_or("")),
            quote(p.rust), quote(&p.file.replace('\\', "/")), p.line, quote(&p.source()))
    }));
    let scenarios = array(SCENARIOS.iter().enumerate().map(|(idx, s)| {
        let sources = array(s.sources.iter().map(|&id| key(id).to_string()));
        let fields = array(s.fields.iter().map(|f| {
            format!(
                r#"{{"label":{},"initial":{},"max":{},"boolean":{}}}"#,
                quote(f.label),
                f.initial,
                f.max,
                f.boolean
            )
        }));
        format!(
            r#"{{"idx":{idx},"id":{},"title":{},"sources":{sources},"note":{},"fields":{fields}}}"#,
            quote(s.id),
            quote(s.title),
            quote(s.note)
        )
    }));
    publish(format!(
        r#"{{"actors":{actors},"chapters":{chapters},"entries":{entries},"scenarios":{scenarios},"seats":[{COMMITTEE_SEATS},{FUNCTIONAL_SEATS},{DIRECT_SEATS}],"national":{},"notice":{}}}"#,
        quote(NATIONAL_LAWS),
        quote(crate::NOTICE)
    ))
}

// 返回条文次序中的索引，网页可据此定位相应段落，不在 JS 重写筛选条件。
fn query_rows(scope: &impl ClauseQuery, actor: Actor) -> String {
    // 两个筛选均保持原序。逐项推进游标，避免为每个匹配从头查找。
    fn indices<'a>(
        scope: &'a impl ClauseQuery,
        matches: impl Iterator<Item = &'a Clause>,
    ) -> String {
        let mut rows = scope.clauses().enumerate();
        array(matches.map(|clause| {
            let (index, _) = rows
                .find(|&(_, row)| std::ptr::eq(row, clause))
                .expect("查询来自同一规范序列");
            index.to_string()
        }))
    }

    let by_actor = indices(scope, scope.for_actor(actor));
    let rights = indices(scope, scope.rights_of(actor));
    format!(
        r#"{{"clauses":{},"for_actor":{by_actor},"rights_of":{rights}}}"#,
        scope.clauses().count()
    )
}

// SAFETY: 按目录序号、主体序号和范围选择查询，结果与 catalogue 采用同一缓冲区。
#[unsafe(no_mangle)]
pub extern "C" fn query_clauses(entry: u32, actor: u32, chapter: u32) -> u64 {
    let (Some(p), Some(&who)) = (all().nth(entry as usize), Actor::ALL.get(actor as usize)) else {
        return publish("null".into());
    };
    publish(match (chapter, p.chapter()) {
        (0, _) => query_rows(p, who),
        (1, Some(ch)) => query_rows(ch, who),
        _ => "null".into(),
    })
}

fn report(result: Evaluation) -> String {
    match result {
        Err(error) => format!(r#"{{"error":{}}}"#, quote(&error.to_string())),
        Ok(report) => {
            let checks = array(
                report
                    .checks
                    .iter()
                    .map(|c| format!("[{},{},{}]", quote(c.label), c.passed, quote(&c.detail))),
            );
            format!(
                r#"{{"passed":{},"summary":{},"checks":{checks}}}"#,
                report.passed(),
                quote(&report.summary)
            )
        }
    }
}

// SAFETY: 唯一导出名称，参数均为值。固定六个参数槽，可用长度由 Rust 校验。
#[unsafe(no_mangle)]
pub extern "C" fn evaluate(
    index: u32,
    len: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
) -> u64 {
    let fields = [a, b, c, d, e, f];
    let result = match (SCENARIOS.get(index as usize), fields.get(..len as usize)) {
        (Some(s), Some(values)) => s.run(values),
        _ => Err(crate::rules::InputError("没有对应的场景或参数过多".into())),
    };
    publish(report(result))
}
// 示例按一条事件序列逐步调用 Bill::apply。投票不足时保留失败前的状态，
// 不替用户推断未进入的阶段，也不把选择解散解释成必然结果。
fn play_bill(first: u32, second: u32, route: u32) -> Result<String, crate::rules::InputError> {
    use crate::rules::{
        Division, InputError, SEATS,
        bill::{Bill, Event},
    };
    let mut bill = Bill::passed(false);
    let signature = Event::SignAndPublish {
        within_one_month: true,
    };
    let mut events = vec![];
    if route > 3 {
        return Err(InputError("未知的法案路径".into()));
    }
    if route >= 1 {
        events.push(Event::Return {
            within_three_months: true,
            adverse_to_public_interest: true,
        });
        events.push(Event::Repass(Division::new(SEATS, first)?));
    }
    if route >= 2 {
        events.push(Event::Dissolve {
            refuses_signature: true,
            no_agreement_after_consultation: true,
            executive_council_consulted: true,
        });
        events.push(Event::Reelect {
            within_three_months: true,
        });
        events.push(Event::Repass(Division::new(SEATS, second)?));
    }
    events.push(if route == 3 {
        Event::RefuseAgain
    } else {
        signature
    });
    let mut stages = vec![bill.stage()];
    let mut stopped = "null".to_string();
    for event in events {
        match bill.apply(event) {
            Ok(stage) => stages.push(stage),
            Err(reason) => {
                stopped = quote(&reason.0);
                break;
            }
        }
    }
    let steps = array(stages.iter().map(|s| quote(&format!("{s:?}"))));
    Ok(format!(r#"{{"steps":{steps},"stopped":{stopped}}}"#))
}

// SAFETY: 三个整数都按值传递，返回值的有效期与 catalogue 相同。
#[unsafe(no_mangle)]
pub extern "C" fn replay(first: u32, second: u32, route: u32) -> u64 {
    publish(
        play_bill(first, second, route)
            .unwrap_or_else(|err| format!(r#"{{"error":{}}}"#, quote(&err.0))),
    )
}
