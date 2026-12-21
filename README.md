# 用 Rust 重寫《香港基本法》

[**打開 Rust 源碼**](https://book-into-code.github.io/hk-basic-law/)　·　[逐條研讀](https://book-into-code.github.io/hk-basic-law/reader.html)　·　[條文定義](src/book)　·　[演算函數](src/rules)　·　[下載離線版](https://github.com/book-into-code/hk-basic-law/releases/latest)

[第二十七條](src/book/rights.rs#L21-L25)有幾項轉述把香港居民列為權利主體？把範圍擴至整個第三章呢？條文 `Provision` 和章 `Chapter` 都實作了 [`trait ClauseQuery`](src/book/query.rs)，兩次查詢用的是同一個 `rights_of` 方法。

```rust
use hk_basic_law::{article, Actor::香港居民, ClauseQuery};

let law = article(27).unwrap();
let chapter = law.chapter().unwrap();

assert_eq!(law.rights_of(香港居民).count(), 3);
assert_eq!(chapter.rights_of(香港居民).count(), 12);
```

[![香港基本法 Rust 源碼，左列為類型目錄，右列逐行顯示 ClauseQuery 的定義、第二十七條的查詢結果及可執行示例](docs/home.webp)](https://book-into-code.github.io/hk-basic-law/#rust/ClauseQuery)

在[源碼頁](https://book-into-code.github.io/hk-basic-law/#rust/ClauseQuery)點 `rights_of` 旁的數字，再選「整章」，示例和結果會一起改變。切回「本條」，翻到[第二十八條](https://book-into-code.github.io/hk-basic-law/#rust/ClauseQuery/28)比較 `for_actor` 和 `rights_of`。書中把人身自由這一項標作「保障」，所以前者找到一項，後者找到零項。數字只反映本書的分類。

本書把《中華人民共和國香港特別行政區基本法》的序言、九章 160 條正文和三個附件寫成 Rust，按 50 個主體整理 336 項規範。命令列與網頁共用查詢方法及 32 個演算場景。網頁透過 WebAssembly 在本機執行 Rust。

## 從類型讀條文

| Rust 定義 | 可以動手試的地方 |
| --- | --- |
| [`struct Provision`](https://book-into-code.github.io/hk-basic-law/#rust/Provision) | 拖動條號，對照 `id`、`clauses` 和 `links` 旁的值。點行號上方的檔名可跳至 GitHub 原始碼。 |
| [`struct Clause`](https://book-into-code.github.io/hk-basic-law/#rust/Clause) | 選一項轉述，看它的主體 `Actor`、性質 `Kind` 和文字 `text` 怎樣配對。 |
| [`enum Actor`](https://book-into-code.github.io/hk-basic-law/#rust/Actor) | 從詞表進入「香港居民」，沿側欄追讀相關條文。 |
| [`条文!`](https://book-into-code.github.io/hk-basic-law/#rust/provision_macro) | 讀宏定義，再[逐行對照第二十七條](https://book-into-code.github.io/hk-basic-law/#code/27)的轉述。 |
| [`Bill::apply`](https://book-into-code.github.io/hk-basic-law/#code/flow) | 逐步回放法案發回、重議、解散、重選與簽署。把第一輪贊成票改為 59，觀察法案停在哪個階段。 |

也可從[條文](https://book-into-code.github.io/hk-basic-law/#article/27)對照政府原文，沿[關聯圖](https://book-into-code.github.io/hk-basic-law/#links/49)追讀第 49、50、70、52 條，或在[全書總譜](https://book-into-code.github.io/hk-basic-law/#score/75)按主體和規範性質查閱各條。按 `/` 搜尋，左右方向鍵翻條，`Esc` 收起側欄。互動設計參考[西遊演算](https://book-into-code.github.io/xiyouji/)。

兩頁首次開啟均顯示**繁體中文（香港）**。用頁首的「繁 / 简」切換，或直接開啟[简体源码页](https://book-into-code.github.io/hk-basic-law/?lang=sc)和[简体研读本](https://book-into-code.github.io/hk-basic-law/reader.html?lang=sc)。繁簡均可搜尋。程式碼保留原檔的字形，方便複製執行。研讀本先顯示 `条文!`，收起程式碼即可連續閱讀轉述。

> 這是獨立的編程與研讀專案。條題、分類、轉述和關聯均由專案整理。演算只核對列明的輸入和條件，不能認定居留權、候選資格、法律效力或案件結果。涉及具體問題，請核對正式法律文本、相關解釋和適用法例。

## 在本機執行

使用 Rust 1.85 或以上版本。函式庫和命令列工具均無第三方 crate 依賴。

```sh
git clone https://github.com/book-into-code/hk-basic-law.git
cd hk-basic-law
cargo run --offline -- rust 27
cargo run --offline -- actor 香港居民 权利
cargo test --offline --test query
cargo doc --offline --no-deps --lib --open
```

### 試算一次表決

[立法會表決](https://book-into-code.github.io/hk-basic-law/#lab/government)中，同樣是 90 人出席、50 票贊成，為甚麼換一種提案，結果就變了？切換到「議員個人提案」，把第二組的贊成票從 20 改為 26，再對照 [`ordinary_vote`](https://book-into-code.github.io/hk-basic-law/#code/member)。

```sh
cargo run --offline -- 75
cargo run --offline -- run government 40 30 50 20
cargo run --offline -- run member     40 30 50 20
```

四個數字依次是選舉委員會組出席、該組贊成、功能團體與分區直接選舉合組出席、該組贊成。兩組合計 90 人到會，達到開會所需的 45 人。

| 演算 | 計算 | 結果 |
| --- | --- | --- |
| 政府法案 | 合計 50 票，90 人出席時需 46 票 | 達到普通表決門檻 |
| 議員個人提案 | 兩組分別得 30 和 20 票，各需 21 和 26 票 | 第二組差 6 票 |

本例只演示一般程序。分母包括出席但未投贊成票的議員。特別表決另有規則，法案通過後的簽署公佈也有獨立條件。參閱[第 75、76 條](https://www.basiclaw.gov.hk/tc/basiclaw/chapter4.html)及[附件二第七項](https://www.basiclaw.gov.hk/tc/basiclaw/annex2.html)。

### 查詢與演算

命令列接受下表所示的簡體參數。網頁可用繁體或簡體搜尋同一組條文。

| 在 `cargo run --` 後輸入 | 用途 |
| --- | --- |
| `目录`、`章 四` | 列出篇章與條號 |
| `全文` | 按順序輸出全書的結構化轉述和出處 |
| `27`、`第二十七条`、`序言`、`附件二` | 閱讀條文轉述及關聯條文，獲取政府網站連結 |
| `代码 44` | 查看實際的 Rust 宏表達 |
| `搜索 通讯 秘密` | 在轉述、主體及規範性質中同時查找多個詞 |
| `主体`、`主体 香港居民 权利` | 列出詞表，或篩選主體及規範性質 |
| `演算` | 列出全部場景、參數順序和預設示例值 |
| `演算 nominate 129 14 15 15 15` | 檢查總提名數和每個界別的最低人數 |
| `演算 dispute 60 60 1` | 追蹤兩屆立法會通過同一原案且再拒簽的路徑 |
| `演算 lease 19850527 20470630 0 0` | 檢查第 121 條的日期和契約類型 |
| `演算 amend 36 24 60 1` | 分別核對第 159 條特區提案所需的三項同意 |

示例值不代表任何實際事件。演算省略全部參數時使用示例輸入，布林值用 `1` 或 `0`。輸入衝突、缺少參數或條號錯誤時程式傳回結束碼 `2`。條件未滿足時仍成功完成計算，傳回 `0`，並指出未滿足的項目。

進入「規則演算」可以按主題切換示例。「條文定義」顯示宏的用法，「演算函數」展示建置時從相應 Rust 模組提取的函數。演算輸入只保留在當前頁面記憶體中。瀏覽器允許本機儲存時，網頁會記住顯示語言和源碼頁配色。

## 條文宏與演算 API

[條文宏](src/book/mod.rs)將主體和規範性質映射為枚舉，避免把「授權」「義務」「禁止」「例外」混作同一種判斷。以下取自[第三章](src/book/rights.rs)，可在所屬模組中使用。

```rust
条文!(27, "表达、集会与劳工权利", [39, 41, 144, 147],
    香港居民 => 权利("享有言论、新闻与出版自由"),
    香港居民 => 权利("可以结社、集会、游行和示威"),
    香港居民 => 权利("有组织和参加工会及罢工的权利和自由"),
)
```

把以下程式存為 `examples/vote.rs`，執行 `cargo run --offline --example vote` 即可看到各項檢查結果。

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

- [票數](src/rules/voting.rs)使用整數區分過半數、全體三分之二和出席者三分之二。演示按附件二 90 席計算，不推斷實際空缺、主持人投票資格或議事規則中的特別情況。
- [法案](src/rules/bill.rs)用 `Stage` 和 `Event` 描述第 49、50、52、70、76 條的普通法案爭議路徑。非法轉移不改變原狀態，未把「可解散」寫成自動解散。月份由輸入確認，不折算成固定天數。
- [選舉](src/rules/election.rs)和[公職](src/rules/office.rs)只檢查所列人數與身份前提，預設輸入的提名和投票有效，且已去重。任期示例只計緊接之前的完整任期。
- [土地契約](src/rules/lease.rs)和[金額計算](src/rules/procedure.rs)分開處理。年租計算假設已另行確認適用第 121 條，以整港元輸入，以港仙傳回，不自動推斷第 122 條的特殊情形。
- [其他前提](src/rules/scope.rs)由使用者給出事實，程式不負責解釋「牴觸」「需要」等概念。

## 核對政府網站文字

源碼頁和研讀本的繁體用詞參照香港特別行政區政府的[繁體版本](https://www.basiclaw.gov.hk/tc/basiclaw/basiclaw.html)，包括[第四章](https://www.basiclaw.gov.hk/tc/basiclaw/chapter4.html)、[附件一](https://www.basiclaw.gov.hk/tc/basiclaw/annex1.html)和[附件二](https://www.basiclaw.gov.hk/tc/basiclaw/annex2.html)。用 `?lang=tc` 或 `?lang=sc` 可指定分享連結的顯示語言。點選「政府網站原文」或註釋連結時會開啟對應語言的政府網頁。兩頁共用[用詞及字形對照表](web/zh-HK.json)，適用範圍限本專案的轉述和介面。

命令列工具核對[香港特別行政區政府基本法網站簡體版](https://www.basiclaw.gov.hk/sc/basiclaw/basiclaw.html)的[序言](https://www.basiclaw.gov.hk/sc/basiclaw/preamble.html)及正文[第一章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter1.html)、[第二章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter2.html)、[第三章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter3.html)、[第四章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter4.html)、[第五章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter5.html)、[第六章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter6.html)、[第七章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter7.html)、[第八章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter8.html)、[第九章](https://www.basiclaw.gov.hk/sc/basiclaw/chapter9.html)。本次對照日期為 2026 年 12 月 22 日（香港時間）。

[附件一](https://www.basiclaw.gov.hk/sc/basiclaw/annex1.html)與[附件二](https://www.basiclaw.gov.hk/sc/basiclaw/annex2.html)按 2021 年修訂、3 月 31 日起施行的版本分項轉述。[附件三](https://www.basiclaw.gov.hk/sc/basiclaw/annex3.html)區分原列項目、增減決定和[另列的在港實施清單](https://www.basiclaw.gov.hk/sc/basiclaw/national-laws.html)。不據歷史決定自行推算某一日期的生效清單。

```sh
cargo run -- sync             # 以 curl 下載並快取政府網站的簡體頁面
cargo run -- 核对             # 離線核對各章條號與附件分項數量
cargo run -- 原文 24          # 查看快取中的政府網站文字及註釋檔案連結
cargo run -- 搜原文 司法 补救  # 只在快取的政府網站正文中搜尋
```

政府網站快取位於當前目錄的 `.official/sc/`，獨立於原始碼套件和離線網頁。快取已有時無須連線。`sync` 按頁下載並驗證，更新快取不會自動修改 Rust 模型。`原文` 整理了換行、空白和列表標號，政府網站註釋檔案另列連結。結構驗證無法證明轉述、程式或頁面具有法律效力。

## 建置和驗證

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --offline -- -D warnings
cargo test --all-targets --offline
cargo test --doc --offline
cargo build --release --offline
```

### 生成離線網頁

[打包器](examples/reader.rs)把 Rust 編譯出的 WebAssembly、源碼片段、樣式與授權條款嵌入 HTML。首次準備工具鏈需要安裝 Wasm 目標，此後可以離線建置。

```sh
rustup target add wasm32-unknown-unknown
sh web/build.sh
```

直接開啟 `dist/index.html` 進入 Rust 源碼頁，或開啟 `dist/reader.html` 進入逐條研讀本。兩份網頁各自獨立執行，放在同一目錄即可互相跳轉。僅連往政府網站、GitHub 等外部連結時需要聯網。GitHub Pages 使用 `gh-pages` 分支根目錄中的建置產物。

下列可選的 [Node.js 對照測試](web/verify.mjs)逐條比較命令列與兩份網頁的定義、查詢結果、場景結果、法案路徑及源碼位置。

```sh
cargo build --locked --offline
node web/verify.mjs dist/index.html
node web/verify.mjs dist/reader.html
```

[瀏覽器測試](web/browser.cjs)需要 Playwright 和對應的瀏覽器。執行 `node web/browser.cjs` 檢查 Chromium，或 `WEBKIT=1 node web/browser.cjs` 檢查 WebKit。預設測試本地離線檔案，可用 `URL` 指定部署地址，用 `BROWSER_PATH` 指定瀏覽器可執行檔案。

### 中文字型與圖示

為讓 iPhone Safari 和離線閱讀器穩定顯示宋體，兩份 HTML 都內嵌了 [Noto Serif HK](https://github.com/google/fonts/tree/main/ofl/notoserifhk) 和 [Noto Serif SC](https://github.com/google/fonts/tree/main/ofl/notoserifsc) 的 WOFF2 字元子集。修改條文或介面後，可用 [subset.py](web/fonts/subset.py) 檢查字形覆蓋。普通建置直接使用已提交的字型檔案。

```sh
python3 -m venv /tmp/hk-law-fonts
/tmp/hk-law-fonts/bin/python -m pip install 'fonttools[woff]==4.60.2'
/tmp/hk-law-fonts/bin/python web/fonts/subset.py --check
# 新增字形時，下載並核對固定版本的上游字型，重新產生子集
/tmp/hk-law-fonts/bin/python web/fonts/subset.py
sh web/build.sh
```

[專案圖示](web/court.svg)以[香港終審法院大樓](https://www.hkcfa.hk/tc/visiting/cfa_building/index.html)的穹頂、山牆和拱門為原型繪製。圖示不含特區區徽。有關政府標識的使用限制，請參閱[香港特區政府禮賓處說明](https://www.protocol.gov.hk/tc/proh/proh.html)。

## 授權

本專案的原創程式碼、圖形和編輯內容採用 [MIT + NO CLAUDE License（MITNC-1.0）](LICENSE)。[上游協議](https://github.com/the-shop/mitnc)的自定義 SPDX 標識為 `LicenseRef-MITNC-1.0`，Cargo 通過 `license-file` 指向完整協議。

該許可排除 Anthropic 及協議所列的其他主體，屬於源碼可用許可。其使用限制不符合[開放源碼定義第 5 條](https://opensource.org/osd)。複製、修改或分發前請閱讀完整條款。

兩份字型子集分別遵循 SIL Open Font License 1.1，詳見 [HK 字型授權](web/fonts/OFL-HK.txt)和 [SC 字型授權](web/fonts/OFL-SC.txt)。離線網頁的說明視窗也包含完整許可。官方法律文本、[政府網站內容](https://www.basiclaw.gov.hk/tc/notices/index.html)及其他第三方材料各自的權利和適用條款保持不變。
