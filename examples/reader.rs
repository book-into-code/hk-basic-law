//! sh web/build.sh 会生成独立的交互图谱与研读本。构建时无需下载第三方 crate。
use hk_basic_law::rules::scenarios::SCENARIOS;
use std::{env, fs, io, path::PathBuf};

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for bytes in bytes.chunks(3) {
        let word = (u32::from(bytes[0]) << 16)
            | (u32::from(*bytes.get(1).unwrap_or(&0)) << 8)
            | u32::from(*bytes.get(2).unwrap_or(&0));
        for i in 0..4 {
            let index = (word >> (18 - i * 6)) & 63;
            out.push(if i <= bytes.len() {
                TABLE[index as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

// 直接嵌入模块，浏览器展示的函数由本次构建的源文件提取。
type Module = (&'static str, &'static str);

macro_rules! module {
    ($path:literal) => {
        ($path, include_str!(concat!("../", $path)))
    };
}

fn source_for(id: &str) -> (Module, &'static str) {
    let voting = module!("src/rules/voting.rs");
    let election = module!("src/rules/election.rs");
    let office = module!("src/rules/office.rs");
    let procedure = module!("src/rules/procedure.rs");
    let bill = module!("src/rules/bill.rs");
    let scope = module!("src/rules/scope.rs");
    let lease = module!("src/rules/lease.rs");
    match id {
        "apply" => (bill, "apply"),
        "government" | "member" => (voting, "ordinary_vote"),
        "repass" | "censure" => (voting, "special_vote"),
        "impeach" => (voting, "impeachment"),
        "amend" => (voting, "amendment"),
        "nominate" => (election, "chief_nomination"),
        "ballot" => (election, "chief_ballot"),
        "functional" | "district" | "committee" => (election, "legco_nomination"),
        "quota" => (election, "composition"),
        "chief" | "president" | "official" => (office, "screen"),
        "term" => (office, "consecutive_terms"),
        "acting" => (office, "acting_officer"),
        "tribunal" => (office, "tribunal"),
        "draft" => (procedure, "screen"),
        "refer" => (procedure, "interpretation_referral"),
        "reserve" => (procedure, "backing"),
        "rent" => (procedure, "annual_rent_cents"),
        "dissolve" => (bill, "dissolution"),
        "dispute" => (bill, "disputed_bill"),
        "legacy" => (scope, "retention"),
        "return" => (scope, "return_local_law"),
        "office" => (scope, "mainland_office"),
        "privacy" => (scope, "communications_exception"),
        "profession" => (scope, "new_profession"),
        "passport" => (scope, "passport"),
        "continuity" => (scope, "continuity"),
        "lease" => (lease, "lease_window"),
        _ => panic!("请指定 {id} 的函数名"),
    }
}

struct Snippet {
    file: &'static str,
    line: usize,
    code: String,
}

// 目录和实现示例均从仓库中截取，起始行与 GitHub 源文件相同。
const BOOK: Module = module!("src/book/mod.rs");
const QUERY: Module = module!("src/book/query.rs");
const BILL: Module = module!("src/rules/bill.rs");
const ITEMS: &[(&str, Module, &str)] = &[
    ("ClauseQuery", QUERY, "pub trait ClauseQuery {"),
    ("ForProvision", QUERY, "impl ClauseQuery for Provision {"),
    ("ForChapter", QUERY, "impl ClauseQuery for Chapter {"),
    ("Provision", BOOK, "pub struct Provision {"),
    ("Clause", BOOK, "pub struct Clause {"),
    ("Chapter", BOOK, "pub struct Chapter {"),
    ("Id", BOOK, "pub enum Id {"),
    ("Actor", BOOK, "Actor {"),
    ("Kind", BOOK, "Kind {"),
    ("article", BOOK, "pub fn article("),
    ("provision_macro", BOOK, "macro_rules! 条文 {"),
    ("Bill", BILL, "pub struct Bill {"),
    ("Stage", BILL, "pub enum Stage {"),
    ("Event", BILL, "pub enum Event {"),
    (
        "Scenario",
        module!("src/rules/scenarios.rs"),
        "pub struct Scenario {",
    ),
    ("Report", module!("src/rules/mod.rs"), "pub struct Report {"),
    ("Check", module!("src/rules/mod.rs"), "pub struct Check {"),
];

fn item_code(module: Module, tag: &str) -> Snippet {
    let lines: Vec<_> = module.1.lines().collect();
    let mut start = lines
        .iter()
        .position(|l| l.trim_start().starts_with(tag))
        .unwrap_or_else(|| panic!("找不到 {tag}"));
    if matches!(tag, "Actor {" | "Kind {") {
        start = lines[..start]
            .iter()
            .rposition(|l| *l == "vocabulary! {")
            .expect("词表宏起点");
    }
    while start > 0 && lines[start - 1].starts_with("#[") {
        start -= 1;
    }
    block(module, start)
}

fn function_code(id: &str) -> Snippet {
    let ((file, src), tag) = source_for(id);
    let signature = format!("fn {tag}(");
    let offset = src
        .lines()
        .position(|l| l.contains(&signature))
        .expect("找不到函数");
    block((file, src), offset)
}

// 本项目的多行声明均以同一缩进处独立的右花括号结尾。
fn block((file, src): Module, offset: usize) -> Snippet {
    let mut lines = src.lines().skip(offset);
    let first = lines.next().expect("找不到可展示的函数");
    let indent = first.len() - first.trim_start().len();
    let mut out = String::from(first.trim_start());
    for line in lines {
        out.push('\n');
        out.push_str(line.get(indent..).unwrap_or(line));
        if line.trim() == "}" && line.len() == indent + 1 {
            return Snippet {
                file,
                line: offset + 1,
                code: out,
            };
        }
    }
    panic!("{file} 第 {} 行的定义没有结尾", offset + 1);
}

const LICENSE: &str = include_str!("../LICENSE");

fn notice(title: &str, text: &str) -> String {
    let content = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(r#"<details class="license"><summary>{title}</summary><pre>{content}</pre></details>"#)
}

fn assemble(template: &str, styles: &str, script: &str, wasm: &[u8]) -> String {
    let mut functions = vec![];
    let mut refs = vec![];
    for id in SCENARIOS.iter().map(|s| s.id).chain(["apply"]) {
        let src = function_code(id);
        functions.push(format!("{}: '{}'", id, base64(src.code.as_bytes())));
        refs.push(format!("{}:['{}',{}]", id, src.file, src.line));
    }
    if script.contains("/*ITEMS*/") {
        for &(name, module, tag) in ITEMS {
            let src = item_code(module, tag);
            functions.push(format!("{name}: '{}'", base64(src.code.as_bytes())));
            refs.push(format!("{name}:['{}',{}]", src.file, src.line));
        }
    }
    let notices = [
        notice("许可协议 · MITNC-1.0", LICENSE),
        notice(
            "繁体字型 · Noto Serif HK · SIL OFL 1.1",
            include_str!("../web/fonts/OFL-HK.txt"),
        ),
        notice(
            "简体字型 · Noto Serif SC · SIL OFL 1.1",
            include_str!("../web/fonts/OFL-SC.txt"),
        ),
    ]
    .join("\n");
    let lang_css = include_str!("../web/language.css")
        .replace(
            "/*SERIF_HK*/",
            &base64(include_bytes!("../web/fonts/serif-hk.woff2")),
        )
        .replace(
            "/*SERIF_SC*/",
            &base64(include_bytes!("../web/fonts/serif-sc.woff2")),
        );
    template
        .replace("<!--ICONS-->", include_str!("../web/icons.svg"))
        .replace("<!--LICENSE-->", &notices)
        .replace("<!--LANGUAGE-->", include_str!("../web/language.html"))
        .replace("/*COURT*/", &base64(include_bytes!("../web/court.svg")))
        .replace("/*STYLES*/", styles)
        .replace("/*RUST_CSS*/", include_str!("../web/atlas/rust.css"))
        .replace("/*CONTROLS*/", include_str!("../web/controls.css"))
        .replace("/*APP*/", script)
        .replace("/*REPOSITORY*/", env!("CARGO_PKG_REPOSITORY"))
        .replace("/*SHARED*/", include_str!("../web/shared.js"))
        .replace("/*LANGUAGE*/", include_str!("../web/language.js"))
        .replace("/*DICTIONARY*/", include_str!("../web/zh-HK.json"))
        .replace("/*ITEMS*/", include_str!("../web/atlas/rust.js"))
        .replace("/*VERSION*/", env!("CARGO_PKG_VERSION"))
        .replace("/*FUNCTIONS*/", &functions.join(",\n"))
        .replace("/*LOCATIONS*/", &refs.join(",\n"))
        .replace("/*WASM*/", &base64(wasm))
        .replace("/*LANG_CSS*/", &lang_css)
}

fn main() -> io::Result<()> {
    let dir =
        env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from);
    let wasm = fs::read(dir.join("wasm32-unknown-unknown/release/hk_basic_law.wasm"))
        .expect("请先运行 sh web/build.sh");
    assert!(wasm.starts_with(b"\0asm") && wasm.len() > 10_000);
    let reader = assemble(
        include_str!("../web/index.html"),
        include_str!("../web/style.css"),
        include_str!("../web/app.js"),
        &wasm,
    );
    // 保留单独导出研读本的用法。
    if let Some(output) = env::args_os().nth(1).map(PathBuf::from) {
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)?;
        }
        return fs::write(output, reader);
    }
    let atlas = assemble(
        include_str!("../web/atlas/index.html"),
        include_str!("../web/atlas/style.css"),
        concat!(
            "/*SHARED*/\n",
            include_str!("../web/atlas/core.js"),
            "\n",
            include_str!("../web/atlas/subjects.js"),
            "\n",
            include_str!("../web/atlas/map.js"),
            "\n",
            include_str!("../web/atlas/lab.js"),
            "\n",
            "/*ITEMS*/\n",
            include_str!("../web/atlas/router.js")
        ),
        &wasm,
    );
    fs::create_dir_all("dist")?;
    fs::write("dist/index.html", atlas)?;
    fs::write("dist/reader.html", reader)?;
    fs::write("dist/LICENSE.txt", LICENSE)?;
    fs::write("dist/.nojekyll", "")?;
    println!("已生成 dist/index.html（Rust 源码与图谱）与 dist/reader.html（研读本）");
    Ok(())
}

#[test]
fn api_items_are_verbatim_and_link_to_the_right_lines() {
    for &(name, module, tag) in ITEMS {
        let src = item_code(module, tag);
        let code = &src.code;
        assert!(code.contains(tag), "{name}");
        assert_eq!(
            code.matches('{').count(),
            code.matches('}').count(),
            "{name}"
        );
        let original = module
            .1
            .lines()
            .skip(src.line - 1)
            .take(code.lines().count());
        assert!(code.lines().eq(original), "{name}");
    }
}

#[test]
fn bundles_all_function_sources() {
    assert_eq!(base64(&[]), "");
    assert_eq!(base64(b"f"), "Zg==");
    assert_eq!(base64(b"fo"), "Zm8=");
    assert_eq!(base64(b"foo"), "Zm9v");
    for id in SCENARIOS.iter().map(|s| s.id).chain(["apply"]) {
        let snippet = function_code(id);
        let src = &snippet.code;
        assert!(src.starts_with("pub ") && src.ends_with('}'));
        assert_eq!(src.matches('{').count(), src.matches('}').count());
        let (module, _) = source_for(id);
        for (a, b) in src.lines().zip(module.1.lines().skip(snippet.line - 1)) {
            assert_eq!(a.trim_start(), b.trim_start());
        }
    }
    assert!(SCENARIOS.iter().all(|s| s.fields.len() <= 6));
}
