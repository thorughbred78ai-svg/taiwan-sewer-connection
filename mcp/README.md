# MCP 調用說明 / MCP Invocation — taiwan-sewer-connection

台灣污水下水道接管查詢入口 / Taiwan Sewer Connection Lookup Portal · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8915`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_sewer_connection_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_sewer_connection_get_api_sources` | GET `/api/sources` | 資料來源與實測/未串接狀態 |
| `taiwan_sewer_connection_get_api_counties` | GET `/api/counties` | 22縣市官方入口/步驟/聯絡 |
| `taiwan_sewer_connection_get_api_route` | GET `/api/route?address=\|county=` | 地址路由至主管縣市（不判定接管） |
| `taiwan_sewer_connection_get_api_coverage` | GET `/api/coverage` | 接管普及率彙總（dataset 26815，6小時快取） |
| `taiwan_sewer_connection_get_api_statuses` | GET `/api/statuses` | 統一狀態分類定義 |
| `taiwan_sewer_connection_get_api_export_csv` | GET `/api/export.csv?dataset=coverage\|counties` | CSV匯出 |
| `taiwan_sewer_connection_get_api_sample_csv` | GET `/api/sample.csv` | 匯入範例CSV（示範資料） |
| `taiwan_sewer_connection_get_api_sample_geojson` | GET `/api/sample.geojson` | 匯入範例GeoJSON（示範資料） |
| `taiwan_sewer_connection_post_api_import` | POST `/api/import` | 施工範圍彙總匯入 |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8915`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8915/api/health
curl -G http://127.0.0.1:8915/api/route --data-urlencode 'address=<縣市>桃園區成功路一段32號'
curl http://127.0.0.1:8915/api/coverage
curl http://127.0.0.1:8915/api/sample.csv | curl -X POST --data-binary @- http://127.0.0.1:8915/api/import
```

## 限制 / Limitations

- 台灣無全國門牌接管查詢API；本平台不判定任何門牌是否接管、不繞登入/驗證，結果非官方證明，接管狀態以官方查詢與主管機關查核為準。
- dataset 26815普及率定義與國土署月統計表不同，勿跨定義混用或排名；正式統計以國土署統計表為準。
- 部分縣市官方系統需登入/驗證（如新北入口401），僅導向不代查。
