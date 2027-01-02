# Taiwan Sewer Connection — Can this address connect?

> **Pain point:** Households cannot tell if sewer connection is available. This portal routes all 22 counties to official lookup with coverage data.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-sewer-connection && cd taiwan-sewer-connection && cargo run --release → http://127.0.0.1:8915`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣污水下水道接管查詢入口（taiwan-sewer-connection）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-sewer-connection)](https://github.com/thorughbred78ai-svg/taiwan-sewer-connection/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-sewer-connection.git && cd taiwan-sewer-connection && cargo run --release`，然後開啟 <http://127.0.0.1:8915>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-sewer-connection/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

Rust axum 單一服務，誠實整合台灣分散的污水下水道接管查詢：22 縣市選擇／地址縣市路由導向官方查詢系統（含操作步驟與主管機關聯絡）、全國接管普及率儀表板、統一狀態分類說明、CSV／GeoJSON 施工範圍期程匯入示範。

> **定位與限制（重要）**：台灣沒有全國門牌接管查詢 API，各縣市官方系統分散且部分需登入／驗證。本平台**不判定**任何門牌是否接管、不爬蟲繞驗證，地址路由僅辨識主管縣市；接管狀態以官方查詢結果與主管機關查核為準，本平台結果**非官方證明**。最快自查：看自來水費帳單「污水下水道使用費」欄位是否有收費。

## 資料來源（實測）

以下於 2026-12-25 逐一實測；只列可達連結，未串接者明標原因，不假造資料：

| 來源 | 上游 | 實測結果（2026-12-25） | 本服務 |
|---|---|---|---|
| 污水下水道用戶接管普及率（國土管理署） | [data.gov.tw/dataset/26815](https://data.gov.tw/dataset/26815) | 免金鑰，CSV／TSV 下載 200，民國 113 年 25 列（含全國／臺灣省／福建省）；全國公共 39.71%、整體處理率 72.09% | `GET /api/coverage` 即時抓取＋6 小時快取，失敗回內建實測快照並標示 stale |
| 臺北市衛工處圖資及使用費查詢 | ssowebmis.pwd.gov.taipei/Fee.aspx | 200（舊 sew.gov.taipei 網域不可達，已改列現行連結） | 查詢入口導向 |
| 新北市污水 GIS 用戶接管查詢 | sewer.ntpc.gov.tw | 入口 401 需登入，已標示；水利局官網 200 | 查詢入口導向 |
| 桃園下水道雲端智慧管理／使用費查詢 | sewergis.tycg.gov.tw/Map/PeopleMap、/SewerageChargeSite/ | 皆 200 | 查詢入口導向 |
| 臺中用戶排水設備線上申請 | tcswg.taichung.gov.tw/BCApply/ | 200；舊 GisJs 即時查詢連結 404，未列入 | 查詢入口導向 |
| 臺南污水 GIS | sewergis.tainan.gov.tw | 200 | 查詢入口導向 |
| 高雄使用費便民服務 | sewergis.kcg.gov.tw（https） | 200（http 不可達，列 https） | 查詢入口導向 |
| 其餘 16 縣市 | 縣市政府官網 | 未找到公開免登入門牌查詢；官網 15 個 200，嘉義縣官網不可達故不列連結 | 通用步驟＋洽主管機關 |
| 國土署月統計表 | nlma.gov.tw 統計表頁 | 200（JS 殼頁）；定義以該表為準，未爬取 | 僅列連結 |
| 全國管線／施工圖層 | — | 未找到可免金鑰串接之全國 GeoJSON／WMS；臺北資料大平臺管線資料集需逐筆下載／申請 | 不假造圖層，改提供匯入示範 |

### 普及率定義警告（重要）

dataset 26815 的公共污水下水道普及率定義／分母與國土管理署月統計表之「接管戶數普及率」不同：本表民國 113 年臺北市 100、桃園 5.44，月統計表 113 年底臺北 88.20、桃園約 27。本服務以資料集原值呈現並於介面標示警告，請勿跨定義混用或排名比較；正式統計以國土署統計表為準。

## 功能

- **查詢入口**：地址縣市路由（僅辨識縣市）＋22 縣市卡片；六都附官方查詢連結、操作步驟、主管機關與電話，其餘縣市附官網與通用步驟，實測註記逐縣市標示
- **普及率儀表板**：全國／中位數／低於 10% 縣市 KPI、22 縣市公共／專用／建築物設施／整體處理率條圖與表格、與全國差距、CSV 下載
- **統一狀態分類**：已接管／部分接管／公告可使用／施工中／規劃中／未規劃／洽主管機關，含定義、判讀依據與下一步（下水道法第 19／21／26／32 條概念）
- **施工匯入示範**：CSV／GeoJSON 施工範圍期程匯入，依狀態／縣市彙總戶數與期程預覽；個資欄位（姓名／電話／地址等）匯入即捨棄，不儲存
- **資料來源頁**：串接狀態、實測結果、未串接原因

## 語言切換

頁首有 **繁中 / EN** 按鈕，可即時切換繁體中文／English：介面、步驟、狀態分類、圖表與表格雙語，偏好存 localStorage（`taiwan-sewer-connection-lang`）。

## REST API

```text
GET  /api/health
GET  /api/sources                                  # 來源與實測狀態
GET  /api/counties                                 # 22 縣市官方入口/步驟/聯絡
GET  /api/route?address=<縣市>桃園區成功路一段32號   # 僅路由縣市，不判定接管
GET  /api/coverage                                 # dataset 26815 普及率彙總
GET  /api/statuses                                 # 統一狀態分類
GET  /api/export.csv?dataset=coverage|counties
GET  /api/sample.csv  /api/sample.geojson          # 匯入範例（示範資料）
POST /api/import                                   # CSV 或 GeoJSON 施工範圍彙總
```

範例程式見 [examples/python.py](examples/python.py)。

## 部署（systemd socket activation）

```bash
cargo build --release
cp systemd/taiwan-sewer-connection.{service,socket} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-sewer-connection.socket   # 127.0.0.1:8915
```

服務閒置 600 秒自動結束（`IDLE_TIMEOUT_SECS=600`，設 0 停用），由 socket 喚醒，常駐記憶體為零。mimalloc 為預設 feature（`--no-default-features` 可停用），unit 已設 `MIMALLOC_ARENA_EAGER_COMMIT=0` 與 `MIMALLOC_PURGE_DELAY=0`。埠號可用 `PORT` 環境變數覆寫（直接執行時）。

## 測試

```bash
cargo test
```

---

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/coverage`、`/route`、`/county`、`/statuses` 指令查詢與普及率更新訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-sewer-connection)](https://github.com/thorughbred78ai-svg/taiwan-sewer-connection/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-sewer-connection.git && cd taiwan-sewer-connection && cargo run --release`, then open <http://127.0.0.1:8915>. Prebuilt Linux x86_64 binary: [Releases](https://github.com/thorughbred78ai-svg/taiwan-sewer-connection/releases).

Creator: HHHuang. License: MIT OR Apache-2.0 (see LICENSE).

A single Rust axum service that honestly integrates Taiwan's fragmented sewer-connection lookups: routing for all 22 counties/cities (county picker and address-to-county routing) to official query systems with steps and authority contacts, a national coverage dashboard, a unified status taxonomy, and a CSV/GeoJSON construction-scope import demo.

> **Positioning and limits (important):** Taiwan has no national address-level sewer API; county systems are separate and some require sign-in/verification. This portal **never determines** whether an address is connected and never scrapes around verification; address routing only identifies the responsible county. Status follows official query results and authority verification; results here are **not an official certificate**. Quickest self-check: see whether the sewerage usage fee is charged on your water bill.

## Data sources (verified)

Each source was checked on 2026-12-25; only reachable links are listed, and non-connected items state why. Nothing is fabricated:

| Source | Upstream | Check result (2026-12-25) | This service |
|---|---|---|---|
| Sewer connection coverage (NLMA) | [data.gov.tw/dataset/26815](https://data.gov.tw/dataset/26815) | No key; CSV/TSV download 200, ROC 113, 25 rows incl. aggregates; national public 39.71%, total treatment 72.09% | `GET /api/coverage`, live fetch + 6-hour cache, embedded verified snapshot fallback flagged stale |
| Taipei Sewerage Systems Office map & fee query | ssowebmis.pwd.gov.taipei/Fee.aspx | 200 (old sew.gov.taipei host unreachable; current link listed) | Portal routing |
| New Taipei sewer GIS household query | sewer.ntpc.gov.tw | Entry 401, sign-in required, flagged; department site 200 | Portal routing |
| Taoyuan sewer cloud system / fee query | sewergis.tycg.gov.tw/Map/PeopleMap, /SewerageChargeSite/ | Both 200 | Portal routing |
| Taichung household drainage online application | tcswg.taichung.gov.tw/BCApply/ | 200; old GisJs live-query link 404, not listed | Portal routing |
| Tainan sewer GIS | sewergis.tainan.gov.tw | 200 | Portal routing |
| Kaohsiung sewerage fee service | sewergis.kcg.gov.tw (HTTPS) | 200 (HTTP unreachable; HTTPS listed) | Portal routing |
| Other 16 counties/cities | County government sites | No public login-free address lookup found; 15 sites 200, Chiayi County site unreachable so no link | Generic steps + ask the authority |
| NLMA monthly statistical table | nlma.gov.tw table page | 200 (JS shell); definitions follow that table; not scraped | Link only |
| National pipeline/construction layer | — | No key-free national GeoJSON/WMS found; Taipei open-data pipeline datasets need per-dataset download/application | No fake layer; import demo instead |

### Coverage definition warning (important)

Dataset 26815's public-sewer coverage definition/denominator differs from the NLMA monthly household-connection rate: this dataset shows Taipei 100 and Taoyuan 5.44 for ROC 113, while the monthly table shows about 88.20 and 27 for end-2024. Values are reproduced as published with an on-screen warning; do not mix or rank across definitions. Official statistics follow the NLMA table.

## Features

- **Lookup portal:** address-to-county routing (county only) plus 22 county cards; the six special municipalities include official query links, steps, authority and phone numbers, other counties include government sites and generic steps, each with its check note
- **Coverage dashboard:** national/median/below-10% KPIs, public/specialized/building/total rates for 22 counties with bars, gap vs national, CSV download
- **Unified status taxonomy:** connected / partially connected / announced service area / under construction / planned / not planned / ask the authority, with definitions, evidence and next steps (Sewerage Act Arts. 19/21/26/32 concepts)
- **Import demo:** CSV/GeoJSON construction scopes aggregated by status/county with schedule preview; personal columns (name/phone/address etc.) are dropped on import and never stored
- **Sources page:** connection status, check results, and reasons for non-connected items

## Language switch

The **繁中 / EN** buttons switch Traditional Chinese/English instantly across UI, steps, taxonomy, charts and tables; the preference is stored in localStorage (`taiwan-sewer-connection-lang`).

## REST API

```text
GET  /api/health
GET  /api/sources                                  # sources and check status
GET  /api/counties                                 # 22 county official entries/steps/contacts
GET  /api/route?address=...                        # county routing only, no determination
GET  /api/coverage                                 # dataset 26815 coverage summary
GET  /api/statuses                                 # unified status taxonomy
GET  /api/export.csv?dataset=coverage|counties
GET  /api/sample.csv  /api/sample.geojson          # import samples (demo data)
POST /api/import                                   # CSV or GeoJSON scope aggregation
```

See [examples/python.py](examples/python.py).

## Deployment (systemd socket activation)

```bash
cargo build --release
cp systemd/taiwan-sewer-connection.{service,socket} ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now taiwan-sewer-connection.socket   # 127.0.0.1:8915
```

The service exits after 600 idle seconds (`IDLE_TIMEOUT_SECS=600`, 0 disables) and is woken by the socket, so resident memory is zero. mimalloc is the default feature (`--no-default-features` disables it); the unit sets `MIMALLOC_ARENA_EAGER_COMMIT=0` and `MIMALLOC_PURGE_DELAY=0`. Override the port with `PORT` when running directly.

## Tests

```bash
cargo test
```


## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/coverage`, `/route`, `/county`, `/statuses` queries plus coverage-update subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8915`，呼叫前先 `curl http://127.0.0.1:8915/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8915` or map it with a generic wrapper).

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務與內嵌 UI 可離線開啟，但上游資料查詢需連線至官方來源（部分來源另需 API 金鑰）；斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service and embedded UI open offline, but upstream data queries require reaching the official sources (some also need an API key); when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## Batch A flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套為 GIS 相關，PMTiles 單檔圖磚尚未整合，明示 cannot_judge 不假造，既有圖層維持原狀。
- 離線行為：本機服務（127.0.0.1:8915）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png 存在，但為改版前擷取、本批未重拍，日夜主題外觀以實機為準（缺口如實）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
