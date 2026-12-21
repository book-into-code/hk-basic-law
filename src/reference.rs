//! 可选的官网核对工具。普通构建、检索与规则演算均不会访问网络。
//! 只解析基本法网站简体中文页面的已知结构，结构变化时返回错误。
use crate::{Id, Provision, all, book::chinese};
use std::{collections::BTreeMap, fs, path::Path, process::Command};

/// 对照文章页和附件三注释中的文件编号。
pub fn instrument_ids(id: Id) -> &'static [u8] {
    match id {
        Id::Article(13 | 19) => &[24],
        Id::Article(22 | 24) => &[15],
        Id::Article(53) => &[18],
        Id::Article(104) => &[27],
        Id::Annex(3) => &[1, 2, 3, 4, 5],
        _ => &[],
    }
}

pub fn instrument_url(no: u8) -> String {
    format!(
        "https://www.basiclaw.gov.hk/filemanager/content/sc/files/basiclawtext/basiclawtext_doc{no}.pdf"
    )
}

pub const NATIONAL_LAWS: &str = "https://www.basiclaw.gov.hk/sc/basiclaw/national-laws.html";

pub type Texts = BTreeMap<Id, String>;

fn extract_content(html: &str) -> Result<String, String> {
    let mut rest = html
        .split_once("<!-- Content Begin -->")
        .and_then(|(_, s)| s.split_once("<!-- Content End -->"))
        .map(|(s, _)| s)
        .ok_or("未找到官网正文边界")?;
    let mut content = String::new();
    while let Some((before, tail)) = rest.split_once("<!--") {
        content.push_str(before);
        rest = tail.split_once("-->").ok_or("页面注释未闭合")?.1;
    }
    content.push_str(rest);
    // 不把页底导航和编者注误当成最后一条正文。相关文件另列链接。
    for boundary in ["<div class=\"nav-btn-wrap", "<div class=\"noteWrap"] {
        if let Some(index) = content.find(boundary) {
            content.truncate(index);
        }
    }
    Ok(content)
}

/// 转成纯文本，保留段落、表格行与列表编号。网页的 # 和 * 为注释标记。
fn plain_text(mut s: &str) -> Result<String, String> {
    let mut lines = String::new();
    let mut item = 0u8;
    let mut pending_item = false;
    loop {
        let (text, tag) = match s.split_once('<') {
            Some((text, tail)) => {
                let (tag, rest) = tail.split_once('>').ok_or("标签未闭合")?;
                s = rest;
                (
                    text,
                    Some(tag.split_ascii_whitespace().next().unwrap_or("")),
                )
            }
            None => (s, None),
        };
        let text = text.trim();
        if !text.is_empty() {
            if text.chars().any(|c| c.is_control() && !c.is_whitespace()) {
                return Err("正文包含未知控制字符".into());
            }
            lines.push_str(text);
            pending_item = false;
        }
        match tag {
            None => break,
            Some("ol") => item = 0,
            Some("li") => {
                item = item.checked_add(1).ok_or("列表过长")?;
                lines.push_str(&format!("\n（{}）", chinese(item)));
                pending_item = true;
            }
            Some("p" | "br" | "tr" | "h2") if !pending_item => lines.push('\n'),
            Some("/td") => lines.push('　'),
            Some(
                "p" | "br" | "tr" | "h2" | "/p" | "/tr" | "/h2" | "/li" | "/ol" | "span" | "/span"
                | "sup" | "/sup" | "table" | "/table" | "th" | "/th" | "td" | "strong" | "/strong",
            ) => {}
            Some(tag) => return Err(format!("正文包含未支持的标签 <{tag}>，请核对网页结构")),
        }
    }
    let output = lines
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
        .replace("&ndash;", "–")
        .replace("&nbsp;", " ");
    if output.is_empty() || output.contains('\u{fffd}') {
        return Err("网页正文为空或字符损坏".into());
    }
    Ok(output)
}

/// 校验整章而非只搜寻一个标题，防止页面结构改变时读到邻条。
pub fn parse_page(p: &Provision, html: &str) -> Result<Texts, String> {
    let content = extract_content(html)?;
    let mut result = Texts::new();
    if let Some(ch) = p.chapter() {
        let chunks: Vec<_> = content.split("<h2>").skip(1).collect();
        if chunks.len() != ch.articles.len() {
            return Err(format!("第{}章条文数与模型不符", ch.number));
        }
        for (entry, chunk) in ch.articles.iter().zip(chunks) {
            let (header, body) = chunk.split_once("</h2>").ok_or("缺少条号结尾")?;
            let Id::Article(n) = entry.id else {
                return Err("正文编号错误".into());
            };
            if header != format!("第{}条", chinese(n)) {
                return Err(format!("预期第{n}条，读到 {header}"));
            }
            let body = body
                .split("<hr")
                .next()
                .unwrap_or("")
                .split("</div>")
                .next()
                .unwrap_or("");
            let text = plain_text(body).map_err(|e| format!("{} {e}", entry.id))?;
            result.insert(entry.id, text);
        }
    } else {
        match p.id {
            Id::Preamble if content.matches("<p>").count() != 3 || content.contains("<h2>") => {
                return Err("序言段落数与预期不符".into());
            }
            Id::Annex(n) => {
                let expected = [12, 9, 6][(n - 1) as usize];
                if !content.contains(&format!("<h2>附件{}", chinese(n)))
                    || content.matches("<li>").count() != expected
                {
                    return Err(format!("附件{n}的标题或分项数与预期不符"));
                }
            }
            _ => {}
        }
        result.insert(p.id, plain_text(&content)?);
    }
    Ok(result)
}

fn download(entry: &Provision) -> Result<String, String> {
    let output = Command::new("curl")
        .args([
            "-q",
            "-fsS",
            "--proto",
            "=https",
            "--max-time",
            "30",
            "--retry",
            "2",
        ])
        .arg(entry.source())
        .output()
        .map_err(|e| format!("无法启动 curl，{e}"))?;
    if !output.status.success() {
        return Err(format!(
            "无法获取 {}，{}",
            entry.source(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|_| "官网响应不是 UTF-8 文档".into())
}

/// 默认只读缓存。显式指定 `refresh` 时才调用 curl，核对成功后再写入。
pub fn load_page(root: &Path, p: &Provision, refresh: bool) -> Result<Texts, String> {
    let path = root.join(format!("{}.html", p.page()));
    let html = if refresh {
        download(p)?
    } else {
        fs::read_to_string(&path).map_err(|e| {
            format!(
                "无法读取 {}（{e}）。可运行 basic-law sync 缓存官方页面",
                path.display()
            )
        })?
    };
    let texts = parse_page(p, &html)?;
    if refresh {
        fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&temp, html).map_err(|e| e.to_string())?;
        fs::rename(temp, path).map_err(|e| e.to_string())?;
    }
    Ok(texts)
}

/// 每页只读一次。所有章节、条号、序言与附件均通过格式核对后返回。
pub fn load_all(root: &Path, refresh: bool) -> Result<Texts, String> {
    let mut texts = Texts::new();
    for p in all() {
        if !texts.contains_key(&p.id) {
            texts.extend(load_page(root, p, refresh)?);
        }
    }
    Ok(texts)
}
