# 用 Rust 重写香港基本法

[**打开交互图谱**](https://books-into-code.github.io/hk-basic-law/)　·　[逐条研读本](https://books-into-code.github.io/hk-basic-law/reader.html)　·　[下载离线版](https://github.com/books-into-code/hk-basic-law/releases/latest)　·　[条文源码](src/book)　·　[演算函数](src/rules)

两页首次打开均显示**繁體中文（香港）**。在页首点击「繁 / 简」即可切换，也可直接打开[简体图谱](https://books-into-code.github.io/hk-basic-law/?lang=sc)或[简体研读本](https://books-into-code.github.io/hk-basic-law/reader.html?lang=sc)。繁简均可搜索。切换时保留已填票数、当前条文和查阅路径，Rust 源码保持原样，便于复制运行。

同样是 90 人出席、50 票赞成，为什么换一种提案方式，结果就变了？

打开[立法会表决](https://books-into-code.github.io/hk-basic-law/#lab/government)，从「政府法案」切到「议员个人提案」。票数保持不变，右侧会显示究竟哪一组未过半。尝试把第二组的赞成票从 20 改到 26，再对照 [Rust 函数](https://books-into-code.github.io/hk-basic-law/#code/member)。

本项目把《中华人民共和国香港特别行政区基本法》的序言、九章 160 条正文和三个附件写成 Rust 类型，按 50 个主体整理 336 项规范。32 个演算场景覆盖九章。命令行与网页运行同一套 Rust 规则，网页通过 WebAssembly 在本机执行。

[![香港基本法图谱的立法会主页，展示议席构成和相关条文](docs/home.webp)](https://books-into-code.github.io/hk-basic-law/)

<details>
<summary>在 iPhone Safari 中查看图谱与第二十七条的繁简对照</summary>

<p>
  <a href="https://books-into-code.github.io/hk-basic-law/?lang=tc"><img width="31%" alt="繁体图谱的立法会主页" src="docs/safari-atlas.webp"></a>
  <a href="https://books-into-code.github.io/hk-basic-law/reader.html?lang=tc#27"><img width="31%" alt="繁体研读本的第二十七条" src="docs/safari-reader.webp"></a>
  <a href="https://books-into-code.github.io/hk-basic-law/reader.html?lang=sc#27"><img width="31%" alt="简体研读本的第二十七条" src="docs/safari-reader-sc.webp"></a>
</p>

截图来自 iPhone 17 模拟器中的 Safari。点击图片即可打开对应页面。

</details>

## 怎样读这张图谱

| 入口 | 可以试一试 |
| --- | --- |
| [主体](https://books-into-code.github.io/hk-basic-law/#people) | 切换到「香港居民」，只看「权利」。点一行转述，侧栏会定位到对应段落。 |
| [条文](https://books-into-code.github.io/hk-basic-law/#article/27) | 从第 27 条进入第 39 条，对照关联条目和政府网站的简体、繁体及英文文本。 |
| [关联](https://books-into-code.github.io/hk-basic-law/#links/49) | 沿第 49、50、70、52 条追踪法案重议与重选。每条连线对应一个编辑标注，可能是原文引用或延伸阅读。 |
| [总谱](https://books-into-code.github.io/hk-basic-law/#score/75) | 每列是一条正文。按主体或规范性质切换行，缩放图谱或拖动标尺，点色块查阅相关段落。 |
| [演算](https://books-into-code.github.io/hk-basic-law/#lab/nominate) | 调整行政长官提名在五个界别中的分布，分别查看总人数与各界别门槛。 |
| [源码](https://books-into-code.github.io/hk-basic-law/#code/flow) | 回放法案发回、重议、解散、重选与签署的路径。把第一轮赞成票改为 59，观察 `Bill::apply` 停在哪个状态。 |

交互参考[西游演算](https://books-into-code.github.io/xiyouji/)。点侧栏里的主体或条文可继续追读，顶部路径可以逐层返回。按 `Esc` 收起侧栏，按 `/` 搜索，用左右方向键翻条。选「整页打开」即可得到对应的分享链接。

<details>
<summary>查看表决、条文关联和法案回放截图</summary>

[![同样的赞成票在两组分别计算](docs/vote.webp)](https://books-into-code.github.io/hk-basic-law/#lab/member)

[![第 49 条的双向条文关联](docs/graph.webp)](https://books-into-code.github.io/hk-basic-law/#links/49)

[![法案回放将当前步骤与实际 Rust 代码对照](docs/flow.webp)](https://books-into-code.github.io/hk-basic-law/#code/flow)

</details>

> 这是独立的编程与研读项目。条题、规范分类、转述和关联均为项目整理。演算只检查列明的输入和条件，不能认定居留权、候选资格、法律效力或案件结果。涉及具体问题，请核对正式法律文本、相关解释和适用法例。

## 先试一次表决

使用 Rust 1.85 或以上版本。库和命令行均无第三方 crate 依赖。

```sh
git clone https://github.com/books-into-code/hk-basic-law.git
cd hk-basic-law
cargo run --offline -- 75
cargo run --offline -- run government 40 30 50 20
cargo run --offline -- run member     40 30 50 20
```

四个数字依次是选举委员会组出席、该组赞成、功能团体与分区直接选举合组出席、该组赞成。两组合计 90 人到会，达到开会所需的 45 人。

| 演算 | 计算 | 结果 |
| --- | --- | --- |
| 政府法案 | 合计 50 票，90 人出席时需 46 票 | 达到普通表决门槛 |
| 议员个人提案 | 两组分别得 30 和 20 票，各需 21 和 26 票 | 第二组差 6 票 |

这只演示一般程序。分母包括出席但未投赞成票的议员。特别表决另有规则，法案通过后的签署公布也有独立条件。参阅[第 75、76 条](https://www.basiclaw.gov.hk/sc/basiclaw/chapter4.html)及[附件二第七项](https://www.basiclaw.gov.hk/sc/basiclaw/annex2.html)。

## 查询与演算

| 在 `cargo run --` 后输入 | 用途 |
| --- | --- |
| `目录`、`章 四` | 列出篇章与条号 |
| `全文` | 按顺序输出全书的结构化转述和出处 |
| `27`、`第二十七条`、`序言`、`附件二` | 阅读条文转述及关联条文，获取官网链接 |
| `代码 44` | 查看实际的 Rust 宏表达 |
| `搜索 通讯 秘密` | 在转述、主体及规范性质中同时查找多个词 |
| `主体`、`主体 香港居民 权利` | 列出词表，或筛选主体及规范性质 |
| `演算` | 列出全部场景、参数顺序和默认示例值 |
| `演算 nominate 129 14 15 15 15` | 检查总提名数和每个界别的最低人数 |
| `演算 dispute 60 60 1` | 跟踪两届立法会通过同一原案且再拒签的路径 |
| `演算 lease 19850527 20470630 0 0` | 检查第 121 条的日期和契约类型 |
| `演算 amend 36 24 60 1` | 分别核对第 159 条特区提案所需的三项同意 |

示例值不代表任何实际事件。演算省略全部参数时使用示例输入，布尔值用 `1` 或 `0`。输入冲突、缺少参数或条号错误时程序返回退出码 `2`。条件未满足时仍成功完成计算，返回 `0`，并指出未满足的项目。

在阅读器中按 `/` 搜索，按左右方向键翻条。进入「规则演算」可以按主题切换示例。「条文定义」显示宏调用，「演算函数」展示构建时从相应 Rust 模块提取的函数。演算输入只保留在当前页面内存中。浏览器允许本地存储时，网页会记住显示语言和图谱配色。

## Rust API

[条文宏](src/book/mod.rs)将主体和规范性质映射为枚举，避免把「授权」「义务」「禁止」「例外」混作同一种判断。下面取自[第三章](src/book/rights.rs)，可在所属模块中使用。

```rust
条文!(27, "表达、集会与劳工权利", [39, 41, 144, 147],
    香港居民 => 权利("享有言论、新闻与出版自由"),
    香港居民 => 权利("可以结社、集会、游行和示威"),
    香港居民 => 权利("有组织和参加工会及罢工的权利和自由"),
)
```

在同一项目的 `examples/` 下可直接调用库。

```rust
use hk_basic_law::{article, rules::{Division, OrdinaryMotion, ordinary_vote}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let entry = article(75).unwrap();
    println!("{}　{}", entry.id, entry.title);
    let a = Division::new(40, 30)?;
    let b = Division::new(50, 20)?;
    let report = ordinary_vote(OrdinaryMotion::MemberProposal, a, b)?;
    assert!(!report.passed());
    println!("{report}");
    Ok(())
}
```

- [票数](src/rules/voting.rs)使用整数区分过半数、全体三分之二和出席者三分之二。演示按附件二 90 席计算，不推断实际空缺、主持人投票资格或议事规则中的特别情况。
- [法案](src/rules/bill.rs)用 `Stage` 和 `Event` 描述第 49、50、52、70、76 条的普通法案争议路径。非法转移不改变原状态，未把“可解散”写成自动解散。月份由输入确认，不折算成固定天数。
- [选举](src/rules/election.rs)和[公职](src/rules/office.rs)只检查所列人数与身份前提，默认输入的提名和投票有效，且已去重。任期示例只计紧接之前的完整任期。
- [土地契约](src/rules/lease.rs)和[金额计算](src/rules/procedure.rs)分开处理。年租计算假设已另行确认适用第 121 条，以整港元输入，以港仙返回，不自动推断第 122 条的特殊情形。
- [其他前提](src/rules/scope.rs)由使用者给出事实，程序不负责解释「抵触」「需要」等概念。

## 核对官网文字

图谱和研读本的繁体用词参照香港特别行政区政府的[繁体版本](https://www.basiclaw.gov.hk/tc/basiclaw/basiclaw.html)，包括[第四章](https://www.basiclaw.gov.hk/tc/basiclaw/chapter4.html)、[附件一](https://www.basiclaw.gov.hk/tc/basiclaw/annex1.html)和[附件二](https://www.basiclaw.gov.hk/tc/basiclaw/annex2.html)。用 `?lang=tc` 或 `?lang=sc` 可指定分享链接的显示语言。点击「政府網站原文」或注释链接时会打开对应语言的政府网页。两页共用[用词及字形对照表](web/zh-HK.json)，适用范围限本项目的转述和界面。

参考[香港特别行政区政府基本法网站](https://www.basiclaw.gov.hk/sc/basiclaw/basiclaw.html)的[序言](https://www.basiclaw.gov.hk/sc/basiclaw/preamble.html)及正文[第一章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter1.html)、[第二章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter2.html)、[第三章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter3.html)、[第四章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter4.html)、[第五章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter5.html)、[第六章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter6.html)、[第七章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter7.html)、[第八章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter8.html)、[第九章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter9.html)。本次对照日期为 2026 年 12 月 22 日（香港时间）。

[附件一](https://www.basiclaw.gov.hk/sc/basiclaw/annex1.html)与[附件二](https://www.basiclaw.gov.hk/sc/basiclaw/annex2.html)按 2021 年修订、3 月 31 日起施行的版本分项转述。[附件三](https://www.basiclaw.gov.hk/sc/basiclaw/annex3.html)区分原列项目、增减决定和[另列的在港实施清单](https://www.basiclaw.gov.hk/sc/basiclaw/national-laws.html)。不据历史决定自行推算某一日期的生效清单。

```sh
cargo run -- sync             # 显式联网，用 curl 缓存官网简体页面
cargo run -- 核对             # 离线核对各章条号与附件分项数量
cargo run -- 原文 24          # 查看缓存中的官网文字及注释文件链接
cargo run -- 搜原文 司法 补救  # 仅在缓存的官网正文中检索
```

官网缓存位于当前目录的 `.official/sc/`，独立于源码包和离线网页。缓存已有时无需联网。`sync` 按页下载并校验，更新缓存不会自动修改 Rust 模型。`原文` 整理了换行、空白和列表标号，官网注释文件另列链接。结构校验无法证明转述、程序或页面具有法律效力。

## 构建和验证

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --all-targets --offline
cargo test --doc --offline
cargo build --release --offline
```

### 生成离线网页

[打包器](examples/reader.rs)把 Rust 编译出的 WebAssembly、源码片段、样式与许可文本嵌入 HTML。首次准备工具链需要安装 Wasm 目标，此后可以离线构建。

```sh
rustup target add wasm32-unknown-unknown
sh web/build.sh
```

直接打开 `dist/index.html` 进入交互图谱，或打开 `dist/reader.html` 进入逐条研读本。两份网页各自独立运行，放在同一目录即可互相跳转。仅访问官网、GitHub 等外部链接时需要联网。GitHub Pages 使用 `gh-pages` 分支根目录中的构建产物。

下列可选的 [Node.js 对照测试](web/verify.mjs)逐条比较命令行与两份网页的定义、场景结果、法案路径及源码位置。

```sh
cargo build --locked --offline
node web/verify.mjs dist/index.html
node web/verify.mjs dist/reader.html
```

[浏览器测试](web/browser.cjs)需要 Playwright 和对应的浏览器。运行 `node web/browser.cjs` 检查 Chromium，或 `WEBKIT=1 node web/browser.cjs` 检查 WebKit。默认测试本地离线文件，可用 `URL` 指定部署地址，用 `BROWSER_PATH` 指定浏览器可执行文件。

### 中文字体与图标

为让 iPhone Safari 和离线阅读器稳定显示宋体，两份 HTML 都内嵌了 [Noto Serif HK](https://github.com/google/fonts/tree/main/ofl/notoserifhk) 和 [Noto Serif SC](https://github.com/google/fonts/tree/main/ofl/notoserifsc) 的 WOFF2 字符子集。修改条文或界面后，可用 [subset.py](web/fonts/subset.py) 检查字形覆盖。普通构建直接使用已提交的字体文件。

```sh
python3 -m venv /tmp/hk-law-fonts
/tmp/hk-law-fonts/bin/python -m pip install 'fonttools[woff]==4.60.2'
/tmp/hk-law-fonts/bin/python web/fonts/subset.py --check
# 新增字形时，下载并校验固定版本的上游字体，重新生成子集
/tmp/hk-law-fonts/bin/python web/fonts/subset.py
sh web/build.sh
```

[项目图标](web/court.svg)以[香港终审法院大楼](https://www.hkcfa.hk/tc/visiting/cfa_building/index.html)的穹顶、山墙和拱门为原型绘制。图标不含特区区徽。有关政府标识的使用限制，请参阅[香港特区政府礼宾处说明](https://www.protocol.gov.hk/tc/proh/proh.html)。

## 许可

本项目的原创代码、图形和编辑内容采用 [MIT + NO CLAUDE License（MITNC-1.0）](LICENSE)。[上游协议](https://github.com/the-shop/mitnc)的自定义 SPDX 标识为 `LicenseRef-MITNC-1.0`，Cargo 通过 `license-file` 指向完整协议。

该许可排除 Anthropic 及协议所列的其他主体，属于源码可用许可。其使用限制不符合[开放源代码定义第 5 条](https://opensource.org/osd)。复制、修改或分发前请阅读完整条款。

两份字体子集分别遵循 SIL Open Font License 1.1，详见 [HK 字体许可](web/fonts/OFL-HK.txt)和 [SC 字体许可](web/fonts/OFL-SC.txt)。离线网页的说明窗口也包含完整许可。官方法律文本、[政府网站内容](https://www.basiclaw.gov.hk/tc/notices/index.html)及其他第三方材料各自的权利和适用条款保持不变。
