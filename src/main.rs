#![forbid(unsafe_code)]

use hk_basic_law::{
    Actor, ClauseQuery, Id, Kind, NOTICE, Provision, all,
    book::{CHAPTERS, chinese, number},
    find,
    reference::{self, NATIONAL_LAWS, instrument_ids, instrument_url},
    rules::scenarios::{SCENARIOS, for_provision, scenario},
    search,
};
use std::{
    env,
    fmt::Write,
    io::{self, Write as _},
    path::Path,
    process::ExitCode,
};

const HELP: &str = "香港基本法 · Rust 学习版
序言 / 九章 160 条 / 三个附件

  basic-law 27                         读第 27 条，也可输入 第二十七条
  basic-law 附件二                     查看附件及关联条文
  basic-law 目录                       查看章次和条号
  basic-law 全文                       按顺序输出全部结构化转述
  basic-law 章 4                       查看第四章各条标题
  basic-law 搜索 通讯                  检索转述，可输入多个关键词
  basic-law 主体 香港居民 权利         按主体及规范性质筛选
  basic-law rust 44                    显示条文的 Rust 表达
  basic-law 演算                       列出可运行的场景及参数
  basic-law 演算 government 40 30 50 20
  basic-law 演算 member 40 30 50 20
  basic-law 原文 24                    从本地缓存读取官网文字
  basic-law 搜原文 司法 补救           在缓存中查找同时出现的词
  basic-law 核对                       离线核对缓存条号和结构
  basic-law sync                       联网获取并校验官网简体页（需 curl）

演算省略全部参数时使用示例值，布尔值用 1 和 0。运行及编译默认离线。";

fn get(id: &str) -> Result<&'static Provision, String> {
    find(id.parse::<Id>()?).ok_or("无此条文".into())
}

fn index(p: &Provision) -> String {
    format!("{}　{}", p.id, p.title)
}

fn sources(p: &Provision, out: &mut String) {
    writeln!(out, "官网　{}", p.source()).unwrap();
    for &n in instrument_ids(p.id) {
        writeln!(out, "参阅文件{n}　{}", instrument_url(n)).unwrap();
    }
    if p.id == Id::Annex(3) {
        writeln!(out, "另见在港实施清单　{NATIONAL_LAWS}").unwrap();
    }
}

fn render(p: &Provision) -> String {
    let mut out = String::new();
    if let Some(ch) = p.chapter() {
        write!(out, "第{}章　{}", chinese(ch.number), ch.title).unwrap();
        if let Some(section) = p.section() {
            write!(out, "　{section}").unwrap();
        }
        out.push('\n');
    }
    writeln!(out, "{}\n", index(p)).unwrap();
    for (i, c) in p.clauses.iter().enumerate() {
        if let Id::Annex(1 | 2) = p.id {
            write!(out, "{:>2}  ", i + 1).unwrap();
        }
        writeln!(out, "{} · {}　{}", c.actor.label(), c.kind.label(), c.text).unwrap();
    }
    let rel = p
        .related()
        .map(|x| x.id.to_string())
        .collect::<Vec<_>>()
        .join("、");
    writeln!(out, "\n关联阅读　{rel}").unwrap();
    for s in for_provision(p.id) {
        writeln!(out, "演算　{}  ({})", s.title, s.id).unwrap();
    }
    sources(p, &mut out);
    out
}

fn run_scenario(id: &str, args: &[String]) -> Result<String, String> {
    let s = scenario(id).ok_or_else(|| format!("无此场景 {id}，用 basic-law 演算 查看清单"))?;
    let input = if args.is_empty() {
        s.defaults()
    } else {
        args.iter()
            .map(|v| {
                v.parse::<u32>()
                    .map_err(|_| format!("请用非负整数表示参数，收到 {v}"))
            })
            .collect::<Result<Vec<_>, _>>()?
    };
    let report = s.run(&input).map_err(|e| {
        let fields = s
            .fields
            .iter()
            .map(|f| f.label)
            .collect::<Vec<_>>()
            .join("、");
        format!("{e}\n参数顺序为 {fields}")
    })?;
    let mut out = format!(
        "{}　{}\n",
        s.title,
        s.sources
            .iter()
            .map(Id::to_string)
            .collect::<Vec<_>>()
            .join("、")
    );
    for (f, value) in s.fields.iter().zip(input) {
        let v = if f.boolean {
            if value == 1 { "是" } else { "否" }.to_owned()
        } else {
            value.to_string()
        };
        writeln!(out, "  {}　{v}", f.label).unwrap();
    }
    writeln!(out, "\n{report}\n{}", s.note).unwrap();
    let mut pages = Vec::new();
    for link in s.sources {
        let url = find(*link).expect("条文索引").source();
        if !pages.contains(&url) {
            writeln!(out, "官网　{url}").unwrap();
            pages.push(url);
        }
    }
    Ok(out)
}

fn run(args: &[String]) -> Result<String, String> {
    let mut out = String::new();
    let Some((cmd, tail)) = args.split_first() else {
        return Ok(HELP.into());
    };
    let root = Path::new(".official/sc");
    match (cmd.as_str(), tail) {
        ("help" | "-h" | "--help" | "帮助", []) => return Ok(HELP.into()),
        ("全文" | "all", []) => {
            for p in all() {
                writeln!(out, "{}", render(p)).unwrap();
            }
        }
        ("目录" | "list", []) => {
            out.push_str("序言\n");
            for ch in &CHAPTERS {
                let entries = ch.articles;
                writeln!(
                    out,
                    "第{}章　{}　{}至{}",
                    chinese(ch.number),
                    ch.title,
                    entries[0].id,
                    entries[entries.len() - 1].id
                )
                .unwrap();
            }
            for p in &hk_basic_law::book::ANNEXES {
                writeln!(out, "{}", index(p)).unwrap();
            }
        }
        ("章" | "chapter", [arg]) => {
            let n = number(arg, 9).ok_or("章号应为 1 至 9")?;
            let ch = &CHAPTERS[n as usize - 1];
            writeln!(out, "第{}章　{}", chinese(n), ch.title).unwrap();
            let mut heading = None;
            for p in ch.articles {
                if p.section() != heading {
                    heading = p.section();
                    writeln!(out, "\n{}", heading.unwrap_or("")).unwrap();
                }
                writeln!(out, "{}", index(p)).unwrap();
            }
        }
        ("搜索" | "search", args) if !args.is_empty() => {
            let query = args.join(" ");
            if query.trim().is_empty() {
                return Err("关键词不能为空".into());
            }
            for entry in search(&query) {
                writeln!(out, "{}", index(entry)).unwrap();
            }
            if out.is_empty() {
                out.push_str("模型中没有匹配项。\n");
            }
        }
        ("主体" | "actor", []) => {
            writeln!(
                out,
                "主体　{}",
                Actor::ALL
                    .iter()
                    .map(|a| a.label())
                    .collect::<Vec<_>>()
                    .join("、")
            )
            .unwrap();
            writeln!(
                out,
                "性质　{}",
                Kind::ALL
                    .iter()
                    .map(|k| k.label())
                    .collect::<Vec<_>>()
                    .join("、")
            )
            .unwrap();
        }
        ("主体" | "actor", [name, ..]) if tail.len() <= 2 => {
            let filter = tail.get(1);
            let actor = Actor::ALL
                .iter()
                .copied()
                .find(|a| a.label() == name)
                .ok_or("没有匹配规范，使用 basic-law 主体 查看可选名称")?;
            for p in all() {
                for c in p.for_actor(actor) {
                    if filter.is_none_or(|k| c.kind.label() == k) {
                        writeln!(out, "{} · {}　{}", p.id, c.kind.label(), c.text).unwrap();
                    }
                }
            }
            if out.is_empty() {
                return Err("没有匹配规范，使用 basic-law 主体 查看可选名称".into());
            }
        }
        ("演算" | "run" | "demo", []) => {
            writeln!(out, "共 {} 个场景，每行给出一组示例参数。", SCENARIOS.len()).unwrap();
            for s in SCENARIOS {
                let values = s
                    .defaults()
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(" ");
                let fields = s
                    .fields
                    .iter()
                    .map(|f| f.label)
                    .collect::<Vec<_>>()
                    .join("、");
                writeln!(
                    out,
                    "\n  basic-law run {} {values}  ·  {}\n    {fields}",
                    s.id, s.title
                )
                .unwrap();
            }
        }
        ("演算" | "run" | "demo", [name, rest @ ..]) => return run_scenario(name, rest),
        ("rust" | "代码", [arg]) => return Ok(get(arg)?.rust.into()),
        ("原文" | "source", [arg]) => {
            let p = get(arg)?;
            let pages = reference::load_page(root, p, false)?;
            writeln!(
                out,
                "{}　官网网页正文（纯文本整理，脚注另列）\n\n{}\n",
                p.id, pages[&p.id]
            )
            .unwrap();
            sources(p, &mut out);
        }
        ("搜原文" | "grep", args) if !args.is_empty() => {
            let terms: Vec<_> = args.iter().flat_map(|s| s.split_whitespace()).collect();
            if terms.is_empty() {
                return Err("关键词不能为空".into());
            }
            let texts = reference::load_all(root, false)?;
            for p in all() {
                if terms.iter().all(|term| texts[&p.id].contains(term)) {
                    writeln!(out, "{}", index(p)).unwrap();
                }
            }
            if out.is_empty() {
                out.push_str("缓存的官网文字中没有匹配项。\n");
            }
        }
        ("核对" | "audit" | "sync", []) => {
            let texts = reference::load_all(root, cmd == "sync")?;
            writeln!(
                out,
                "已核对序言、九章 160 条及三个附件的页面结构，共 {} 项。",
                texts.len()
            )
            .unwrap();
            out.push_str("结构核对不验证转述和解释的法律准确性。\n");
        }
        ("article" | "条文", [arg]) => return Ok(render(get(arg)?)),
        ("annex" | "附件", [n]) => return Ok(render(get(&format!("附件{n}"))?)),
        (_, []) => return Ok(render(get(cmd)?)),
        _ => return Err("命令或参数数量不正确，运行 basic-law --help 查看用法".into()),
    }
    Ok(out)
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(output) => {
            if let Err(err) = writeln!(io::stdout().lock(), "{}\n\n{NOTICE}", output.trim_end()) {
                if err.kind() != io::ErrorKind::BrokenPipe {
                    eprintln!("输出失败，{err}");
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("错误　{err}");
            ExitCode::from(2)
        }
    }
}
