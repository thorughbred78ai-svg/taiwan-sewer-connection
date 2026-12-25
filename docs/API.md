# API 說明 / API Reference — taiwan-sewer-connection

台灣污水下水道接管查詢入口 / Taiwan Sewer Connection Lookup Portal · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8915`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

誠實整合分散的縣市官方查詢：22縣市入口/步驟/聯絡、地址僅辨識主管縣市路由、全國接管普及率儀表板、統一狀態分類、施工範圍匯入彙總示範。Routes to official county systems; never determines whether an address is connected.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8915
curl http://127.0.0.1:8915/api/health
```

環境變數 / Environment: `PORT`（預設8915，直接執行時）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。systemd socket activation範例在`systemd/`。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

查詢參數URL-encode中文。import為raw body（非JSON包裝）；個資欄位（姓名/電話/地址等）匯入即捨棄、不儲存。範例程式見`examples/python.py`。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 台灣無全國門牌接管查詢API；本平台不判定任何門牌是否接管、不繞登入/驗證，結果非官方證明，接管狀態以官方查詢與主管機關查核為準。
- dataset 26815普及率定義與國土署月統計表不同，勿跨定義混用或排名；正式統計以國土署統計表為準。
- 部分縣市官方系統需登入/驗證（如新北入口401），僅導向不代查。

- 僅綁127.0.0.1、免金鑰；coverage會即時抓data.gov.tw。Agent不得把路由結果講成接管判定；地址屬個資，勿寫入公開文件/日誌，查詢只需縣市層級時優先用county參數。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.
