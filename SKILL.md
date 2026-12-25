---
name: taiwan-sewer-connection
description: "Routes Taiwan sewer-connection inquiries to the responsible county's official query system, shows connection-coverage statistics (data.gov.tw 26815), a unified status taxonomy, and CSV/GeoJSON construction-scope import summaries. 使用者問某地址/縣市污水下水道是否接管、去哪查、接管普及率、接管狀態分類，或要彙總施工範圍CSV/GeoJSON時。Use for Taiwan sewer connection lookup routing, coverage statistics, status definitions, or construction-scope import summaries."
---

# 台灣污水下水道接管查詢入口（taiwan-sewer-connection）

**Taiwan Sewer Connection Lookup Portal** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-sewer-connection

## 用途與觸發時機 / Purpose & when to use

誠實整合分散的縣市官方查詢：22縣市入口/步驟/聯絡、地址僅辨識主管縣市路由、全國接管普及率儀表板、統一狀態分類、施工範圍匯入彙總示範。Routes to official county systems; never determines whether an address is connected.

觸發：使用者問某地址/縣市污水下水道是否接管、去哪查、接管普及率、接管狀態分類，或要彙總施工範圍CSV/GeoJSON時。Use for Taiwan sewer connection lookup routing, coverage statistics, status definitions, or construction-scope import summaries.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-sewer-connection.git
cd taiwan-sewer-connection
cargo run --release   # http://127.0.0.1:8915
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8915/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8915，直接執行時）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。systemd socket activation範例在`systemd/`。

服務僅綁 `127.0.0.1:8915`、無登入。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON status/service/version/port |
| GET | `/api/sources` | 資料來源與實測/未串接狀態 | - | JSON來源清單 |
| GET | `/api/counties` | 22縣市官方入口/步驟/聯絡 | - | JSON counties+disclaimer |
| GET | `/api/route?address=\|county=` | 地址路由至主管縣市（不判定接管） | address含縣市名，或county代碼 | JSON county或null+disclaimer |
| GET | `/api/coverage` | 接管普及率彙總（dataset 26815，6小時快取） | - | JSON；上游失敗回內建快照並標stale |
| GET | `/api/statuses` | 統一狀態分類定義 | - | JSON statuses |
| GET | `/api/export.csv?dataset=coverage\|counties` | CSV匯出 | dataset預設coverage | text/csv |
| GET | `/api/sample.csv` | 匯入範例CSV（示範資料） | - | text/csv：county,district,status,start,end,households,note |
| GET | `/api/sample.geojson` | 匯入範例GeoJSON（示範資料） | - | application/geo+json |
| POST | `/api/import` | 施工範圍彙總匯入 | raw body：CSV文字，或以{開頭之GeoJSON FeatureCollection | JSON依狀態/縣市彙總戶數與期程 |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8915/api/health
curl -G http://127.0.0.1:8915/api/route --data-urlencode 'address=桃園市桃園區成功路一段32號'
curl http://127.0.0.1:8915/api/coverage
curl http://127.0.0.1:8915/api/sample.csv | curl -X POST --data-binary @- http://127.0.0.1:8915/api/import
```

## 輸入輸出 / Input & output notes

查詢參數URL-encode中文。import為raw body（非JSON包裝）；個資欄位（姓名/電話/地址等）匯入即捨棄、不儲存。範例程式見`examples/python.py`。

## 限制 / Limitations

- 台灣無全國門牌接管查詢API；本平台不判定任何門牌是否接管、不繞登入/驗證，結果非官方證明，接管狀態以官方查詢與主管機關查核為準。
- dataset 26815普及率定義與國土署月統計表不同，勿跨定義混用或排名；正式統計以國土署統計表為準。
- 部分縣市官方系統需登入/驗證（如新北入口401），僅導向不代查。

## 安全 / Safety

僅綁127.0.0.1、免金鑰；coverage會即時抓data.gov.tw。Agent不得把路由結果講成接管判定；地址屬個資，勿寫入公開文件/日誌，查詢只需縣市層級時優先用county參數。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣污水下水道接管查詢入口，本機 Rust axum 服務（`http://127.0.0.1:8915`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Sewer Connection Lookup Portal, a local Rust axum service at `http://127.0.0.1:8915`. Health-check first, call the endpoints above, and report results together with the stated limitations.
