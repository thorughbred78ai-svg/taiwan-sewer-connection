#!/usr/bin/env python3
"""Telegram query/push example for taiwan-sewer-connection.

Standard library only. The bot token is read from the environment and is
never stored in this repository. Only chat IDs listed in
TELEGRAM_ALLOWED_CHAT_IDS may query data or subscribe to pushes.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("SEWER_API_BASE", "http://127.0.0.1:8915").rstrip("/")
STATE_PATH = Path(os.environ.get("TELEGRAM_STATE_PATH", "telegram_subscriptions.json"))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "86400"))
MAX_MESSAGE = 3900

HELP = """台灣污水下水道接管查詢入口 / Taiwan sewer connection
/coverage [縣市] - 接管普及率彙總
/route <地址> - 地址路由至主管縣市官方查詢（不判定接管）
/county <縣市> - 縣市官方入口與聯絡
/statuses - 統一狀態分類
/subscribe [縣市] - 訂閱普及率更新推播
/unsubscribe - 取消訂閱
/subscriptions - 查看訂閱
/id - 顯示 chat id（設定白名單用）
也可直接輸入：普及率
本平台不判定門牌是否接管，結果非官方證明；最快自查水費帳單污水下水道使用費欄位。"""
ALIASES = {"普及率": "/coverage"}

PUSH_HEADING = "🔔 普及率更新"


def format_coverage_row(row: dict[str, Any]) -> str:
    return (
        f"{row.get('city_zh', '')}：公共 {row.get('public_sewer_pct', '?')}%｜"
        f"專用 {row.get('specialized_pct', '?')}%｜整體處理率 {row.get('total_treatment_pct', '?')}%"
    )


def format_coverage(data: dict[str, Any], keyword: str = "") -> str:
    counties = data.get("counties") or []
    if keyword:
        rows = [r for r in counties if keyword in str(r.get("city_zh", ""))]
        if not rows:
            return f"📊 接管普及率\n查無「{keyword}」。"
        body = "\n".join(format_coverage_row(r) for r in rows)
        return clip(f"📊 接管普及率（民國 {data.get('year_roc', '?')} 年）\n{body}\n{data.get('definition_warning_zh', '')}")
    national = data.get("national") or {}
    lines = [
        f"📊 接管普及率彙總（民國 {data.get('year_roc', '?')} 年，dataset 26815）",
        f"全國：公共 {national.get('public_sewer_pct', '?')}%｜整體處理率 {national.get('total_treatment_pct', '?')}%",
        f"縣市中位數（公共）：{data.get('median_public_sewer_pct', '?')}%｜低於 10%：{data.get('below_10pct_count', '?')} 縣市",
    ]
    if data.get("highest"):
        lines.append("最高：" + format_coverage_row(data["highest"]))
    if data.get("lowest"):
        lines.append("最低：" + format_coverage_row(data["lowest"]))
    if data.get("stale"):
        lines.append("（上游抓取失敗，顯示內建實測快照）")
    lines.append(str(data.get("definition_warning_zh", "")))
    return clip("\n".join(lines))


def format_county(county: dict[str, Any]) -> str:
    lines = [f"🏛️ {county.get('name_zh', '')}｜{county.get('authority_zh', '')}"]
    if county.get("phone"):
        lines.append(f"電話：{county['phone']}")
    if county.get("query_url"):
        lines.append(f"官方查詢：{county['query_url']}")
    elif county.get("gov_url"):
        lines.append(f"縣市官網：{county['gov_url']}")
    steps = county.get("steps_zh") or []
    if steps:
        lines.append("步驟：" + "；".join(str(s) for s in steps[:4]))
    if county.get("note_zh"):
        lines.append(str(county["note_zh"]))
    return "\n".join(lines)


def format_route(data: dict[str, Any]) -> str:
    if not data.get("matched"):
        return f"🧭 地址路由\n{data.get('disclaimer_zh', '無法辨識縣市。')}"
    return clip("🧭 地址路由（僅辨識主管縣市，不判定接管）\n"
                + format_county(data.get("county") or {})
                + f"\n{data.get('disclaimer_zh', '')}")


def format_statuses(data: dict[str, Any]) -> str:
    statuses = data.get("statuses") or []
    lines = [f"🏷️ 統一狀態分類（{len(statuses)} 類）"]
    for s in statuses:
        if isinstance(s, dict):
            name = s.get("name_zh") or s.get("label_zh") or s.get("id") or ""
            desc = s.get("definition_zh") or s.get("description_zh") or ""
            lines.append(f"- {name}" + (f"：{desc}" if desc else ""))
        else:
            lines.append(f"- {s}")
    return clip("\n".join(lines))


def fetch_items(keyword: str = "") -> list[dict[str, Any]]:
    data = api_get("/api/coverage")
    items = []
    for row in data.get("counties") or []:
        if keyword and keyword not in str(row.get("city_zh", "")):
            continue
        items.append({
            "id": f"{row.get('year_roc', '')}|{row.get('city_zh', '')}|{row.get('public_sewer_pct', '')}|{row.get('total_treatment_pct', '')}",
            "text": "📊 " + format_coverage_row(row) + f"（民國 {row.get('year_roc', '?')} 年）",
        })
    return items


def handle_command(command: str, arg: str) -> str | None:
    if command == "/coverage":
        return format_coverage(api_get("/api/coverage"), arg)
    if command == "/route":
        if not arg:
            return "用法：/route 桃園市桃園區成功路一段32號（僅路由縣市，不判定接管）"
        return format_route(api_get("/api/route", {"address": arg}))
    if command == "/county":
        if not arg:
            return "用法：/county 桃園市"
        counties = api_get("/api/counties").get("counties", [])
        matched = [c for c in counties if arg in str(c.get("name_zh", ""))]
        if not matched:
            return f"查無縣市「{arg}」。"
        return clip("\n\n".join(format_county(c) for c in matched[:3]))
    if command == "/statuses":
        return format_statuses(api_get("/api/statuses"))
    return None


def format_sample() -> str:
    return format_coverage_row({"city_zh": "桃園市", "public_sewer_pct": 5.44,
                                "specialized_pct": 0, "total_treatment_pct": 0})


def self_test_extra() -> None:
    assert "桃園市" in format_sample()
    assert "不判定" in format_route({"matched": True, "county": {"name_zh": "桃園市"},
                                     "disclaimer_zh": "不判定是否接管"})


def dry_run() -> str:
    return format_coverage(api_get("/api/coverage"))


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=90) as resp:
        return json.loads(resp.read().decode("utf-8"))


def clip(text: str) -> str:
    return text if len(text) <= MAX_MESSAGE else text[: MAX_MESSAGE - 20] + "\n…（已截斷）"


def load_state() -> dict[str, Any]:
    if not STATE_PATH.exists():
        return {"subscriptions": {}}
    try:
        data = json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"subscriptions": {}}
    if not isinstance(data.get("subscriptions"), dict):
        data["subscriptions"] = {}
    return data


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(STATE_PATH.suffix + ".tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def subscribe(chat_id: Any, keyword: str, state: dict[str, Any]) -> str:
    items = fetch_items(keyword)
    state["subscriptions"][str(chat_id)] = {
        "keyword": keyword,
        "seen_ids": [str(item["id"]) for item in items if item.get("id")],
    }
    save_state(state)
    return f"已訂閱「{keyword or '全部'}」推播（目前 {len(items)} 筆作為基準，不補推舊資料）。"


def new_push_messages(state: dict[str, Any]) -> list[tuple[str, str]]:
    """Return (chat_id, text) for newly seen matching items; updates state."""
    messages: list[tuple[str, str]] = []
    changed = False
    for chat_id, sub in list(state.get("subscriptions", {}).items()):
        keyword = str(sub.get("keyword") or "")
        items = fetch_items(keyword)
        seen = set(sub.get("seen_ids") or [])
        fresh = [item for item in items if str(item.get("id")) not in seen]
        if fresh:
            body = "\n\n".join(item["text"] for item in fresh[:5])
            messages.append((chat_id, clip(f"{PUSH_HEADING}（{keyword or '全部'}，共 {len(fresh)} 筆）\n\n{body}")))
        sub["seen_ids"] = [str(item["id"]) for item in items if item.get("id")]
        changed = True
    if changed:
        save_state(state)
    return messages


def handle_text(chat_id: Any, text: str, state: dict[str, Any]) -> str:
    text = (text or "").strip()
    if text in {"/id", "id"}:
        return f"chat id: {chat_id}\n請將此值加入 TELEGRAM_ALLOWED_CHAT_IDS 後重新啟動。"
    if not is_authorized(chat_id):
        return "未授權的 chat。請先傳 /id，並由管理者加入白名單。"
    if text in ALIASES:
        text = ALIASES[text]
    parts = text.split(maxsplit=1)
    command = parts[0].split("@", 1)[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    try:
        if command in {"/start", "/help"}:
            return HELP
        if command == "/subscribe":
            return subscribe(chat_id, arg, state)
        if command == "/unsubscribe":
            existed = state["subscriptions"].pop(str(chat_id), None) is not None
            save_state(state)
            return "已取消訂閱。" if existed else "目前沒有訂閱。"
        if command == "/subscriptions":
            sub = state["subscriptions"].get(str(chat_id))
            return f"目前訂閱：{sub.get('keyword') or '全部'}" if sub else "目前沒有訂閱。"
        result = handle_command(command, arg)
        if result is not None:
            return result
    except Exception as exc:  # keep bot alive; never echo token-bearing URLs
        return f"查詢失敗：{type(exc).__name__}。請確認本機平台已啟動（{API_BASE}）。"
    return HELP


class Telegram:
    def __init__(self, token: str):
        self.base = f"https://api.telegram.org/bot{token}"

    def call(self, method: str, payload: dict[str, Any]) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base}/{method}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req, timeout=40) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def send(self, chat_id: Any, text: str) -> None:
        self.call("sendMessage", {"chat_id": chat_id, "text": clip(text), "disable_web_page_preview": True})


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is required", file=sys.stderr)
        return 2
    if not allowed_chat_ids():
        print("TELEGRAM_ALLOWED_CHAT_IDS is empty; only /id will answer", file=sys.stderr)
    tg = Telegram(token)
    state = load_state()
    offset = 0
    next_push = time.monotonic() + PUSH_INTERVAL_SECS
    while True:
        try:
            data = tg.call("getUpdates", {"offset": offset, "timeout": 5})
            for update in data.get("result", []):
                offset = max(offset, int(update.get("update_id", 0)) + 1)
                message = update.get("message") or {}
                chat_id = (message.get("chat") or {}).get("id")
                if chat_id is not None and message.get("text"):
                    tg.send(chat_id, handle_text(chat_id, message["text"], state))
            if time.monotonic() >= next_push:
                for chat_id, text in new_push_messages(state):
                    if is_authorized(chat_id):
                        tg.send(chat_id, text)
                next_push = time.monotonic() + PUSH_INTERVAL_SECS
        except KeyboardInterrupt:
            return 0
        except Exception as exc:
            print(f"polling error: {type(exc).__name__}", file=sys.stderr)
            time.sleep(5)


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123"
    state: dict[str, Any] = {"subscriptions": {}}
    assert "未授權" in handle_text(999, "/help", state)
    assert "123" in handle_text(123, "/id", state)
    self_test_extra()
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="offline logic test")
    parser.add_argument("--dry-run", action="store_true", help="query local API and print, no Telegram")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(dry_run())
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
