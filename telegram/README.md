# Telegram 查詢與推播範例 / Telegram query & push example

以 Python 標準函式庫（免安裝套件）串接本機 `taiwan-sewer-connection` REST API，提供 Telegram 指令查詢與訂閱推播。台灣沒有全國門牌接管查詢 API；本平台不判定任何門牌是否接管、不繞驗證，結果非官方證明，接管狀態以官方查詢與主管機關查核為準。

A standard-library-only Python example that connects this platform's local REST API to Telegram for command queries and subscription pushes. There is no national address-level connection API; this platform never determines whether an address is connected and is not an official certificate.

## 安全 / Security

- Bot token 只從環境變數 `TELEGRAM_BOT_TOKEN` 讀取，**不要寫入 repo、不要貼到公開聊天室**。
- 只有 `TELEGRAM_ALLOWED_CHAT_IDS` 白名單內的 chat 可查詢與訂閱；未授權者僅能用 `/id` 取得自己的 chat id。
- 訂閱狀態存於本機 `telegram_subscriptions.json`（已列入 `telegram/.gitignore`），不含 token。

The token is read only from `TELEGRAM_BOT_TOKEN`; never commit it. Only allow-listed chat IDs can query or subscribe; others can only use `/id`.

## 啟動 / Run

先啟動平台（`http://127.0.0.1:8915`），向 BotFather 建立自己的 bot，然後：

```bash
export TELEGRAM_BOT_TOKEN='（你的 bot token）'
export TELEGRAM_ALLOWED_CHAT_IDS='（你的 chat id，多個以逗號分隔）'
python3 telegram/bot.py
```

不知道 chat id 時，先只設 token 啟動，對 bot 傳 `/id`，再把回覆值加入白名單並重新啟動。

可選環境變數：`SEWER_API_BASE`（預設 `http://127.0.0.1:8915`）、`TELEGRAM_PUSH_INTERVAL_SECS`（推播檢查間隔，預設 86400 秒）、`TELEGRAM_STATE_PATH`。

## 指令 / Commands

| 指令 | 說明 |
|---|---|
| `/coverage [縣市]` | 接管普及率彙總（dataset 26815，附定義警告） |
| `/route <地址>` | 地址路由至主管縣市官方查詢（不判定接管） |
| `/county <縣市>` | 縣市官方入口、步驟與聯絡 |
| `/statuses` | 統一狀態分類 |
| `/subscribe [關鍵字]` | 訂閱推播（以目前資料為基準，不補推舊資料） |
| `/unsubscribe`、`/subscriptions` | 取消／查看訂閱 |
| `/id` | 顯示 chat id |

## 測試 / Test

```bash
python3 telegram/bot.py --self-test          # 離線邏輯測試
python3 -m unittest discover -s telegram -v  # 單元測試（含 mock 推播去重）
python3 telegram/bot.py --dry-run            # 查詢本機 API 並印出，不連 Telegram
```

## 限制 / Limitations

- 範例採 long polling、單機 JSON 狀態，適合個人／小規模使用；多人正式服務請改 webhook、資料庫與權限控管。
- 推播以資料 id 去重；平台未啟動或上游資料未更新時不會推播。
- 推播來源為普及率資料集（年度統計）；預設檢查間隔 1 天，數值變動才推播。
- 普及率定義與國土署月統計表不同，勿跨定義混用或排名比較。
