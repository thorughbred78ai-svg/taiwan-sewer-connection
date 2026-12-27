// 台灣污水下水道接管查詢入口 / Taiwan Sewer Connection Lookup Portal
// Creator: HHHuang. License: MIT.
//
// 定位（誠實整合，非官方證明）：台灣沒有全國門牌接管查詢 API，各縣市
// 官方查詢系統分散且多需在官方站輸入地址（部分需登入/驗證）。本服務
// 不假造接管判定、不爬蟲繞驗證，只做：
//   1. 縣市選擇 / 地址縣市路由 -> 導向該縣市官方查詢系統 + 操作步驟
//      + 主管機關聯絡（連結於 2026-12-25 逐一實測可達才列入；
//      新北市 GIS 回 401 需登入、台中舊 GisJs 連結 404 已改列現行系統，
//      嘉義縣政府官網實測不可達故不列連結，僅標示洽縣府）。
//   2. 全國接管普及率儀表板：政府資料開放平臺 dataset 26815
//      「污水下水道用戶接管普及率」（國土管理署，免金鑰，實測 CSV/TSV
//      可下載，民國 113 年、25 列含全國/臺灣省/福建省彙總）。
//      注意：該開放資料集數值（如臺北市 100、桃園市 5.44）與國土署
//      月統計表之接管戶數普及率（如 113 年底臺北 88.20、桃園約 27）
//      定義/分母不同，本服務以資料集原值呈現並標示，勿直接混用比較。
//   3. 統一狀態分類說明（已接管/部分接管/公告可使用/施工中/規劃中/
//      未規劃/洽主管機關）與判讀依據（水費單使用費欄位、官方查詢、
//      公告可使用地區、下水道法第 19/21/26/32 條概念）。
//   4. CSV / GeoJSON 施工範圍期程匯入示範（本機解析彙總，個資欄位
//      匯入即捨棄，不儲存）。
// 已開放管線/施工位置圖層：未找到可免金鑰直接串接之全國污水管線
// GeoJSON/WMS 服務（臺北資料大平臺有管線資料集但需逐筆申請/下載），
// 故僅於資料來源頁列出官方入口連結，不假造圖層。
//
// 上游抓取以系統 curl 子程序進行（與同系列專案一致，免額外 HTTP 相依）；
// 服務端快取 6 小時，抓取失敗回內建 113 年實測快照並標示 stale。

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post},
    Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const INDEX: &str = include_str!("index.html");
const CACHE_TTL_SECS: u64 = 6 * 3600;
const URL_COVERAGE: &str = "https://opdadm.moi.gov.tw/api/v1/no-auth/resource/api/dataset/C0A3F730-3F32-43EB-88DE-2F156E7FC4C0/resource/A2EEAD95-CC69-473C-BE3B-50EB477EB9B3/download";

// 2026-12-25 實測快照（dataset 26815，民國 113 年），僅作上游失敗備援。
const SNAPSHOT_TSV: &str = "City\tpubsewer\tspecializedsewer\tbuildingfacilities\tTotal\tyear\n\
新北市\t67.26\t32.78\t11.32\t100\t113\n台北市\t100\t4.25\t2.92\t100\t113\n\
桃園市\t5.44\t31.08\t27.28\t63.81\t113\n台中市\t17.07\t14.88\t18.61\t50.56\t113\n\
台南市\t22.22\t5.57\t20\t47.8\t113\n高雄市\t55.39\t8\t21.07\t84.47\t113\n\
臺灣省\t12.71\t8.69\t22.4\t43.8\t113\n宜蘭縣\t33.9\t7.12\t15.41\t56.43\t113\n\
新竹縣\t16.82\t27.06\t42.35\t86.23\t113\n苗栗縣\t12.99\t4.32\t17.96\t35.26\t113\n\
彰化縣\t0.73\t4.1\t34.97\t39.8\t113\n南投縣\t4.45\t2.69\t20.09\t27.23\t113\n\
雲林縣\t6.06\t2.6\t25.21\t33.87\t113\n嘉義縣\t8.95\t2.84\t10.58\t22.37\t113\n\
屏東縣\t16.25\t3.13\t14.26\t33.64\t113\n台東縣\t0.85\t0.44\t13.69\t14.98\t113\n\
花蓮縣\t33.6\t1.59\t10.36\t45.56\t113\n澎湖縣\t0\t1.85\t26.29\t28.14\t113\n\
基隆市\t37.89\t43.84\t9.52\t91.25\t113\n新竹市\t17.94\t25.48\t27.36\t70.78\t113\n\
嘉義市\t0\t4.27\t19.4\t23.67\t113\n福建省\t36.75\t0.18\t0.17\t37.09\t113\n\
金門縣\t33.6\t0\t0.18\t33.79\t113\n連江縣\t69.6\t1.98\t0\t71.58\t113\n\
全國\t39.71\t14.58\t17.79\t72.09\t113\n";

#[derive(Clone)]
struct App {
    cache: Arc<Mutex<HashMap<String, (Instant, String)>>>,
}

async fn curl_text(url: &str) -> Result<String, String> {
    let out = tokio::process::Command::new("curl")
        .args([
            "-sL",
            "-m",
            "60",
            "-A",
            "taiwan-sewer-connection/1.0 (+https://github.com/thorughbred78ai-svg/taiwan-sewer-connection)",
            url,
        ])
        .output()
        .await
        .map_err(|e| format!("curl spawn failed: {e}"))?;
    if out.stdout.is_empty() {
        return Err(format!(
            "upstream empty response (curl exit {:?})",
            out.status.code()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

async fn fetch_cached(app: &App, url: &str) -> Result<(String, bool, u64), String> {
    {
        let cache = app.cache.lock().unwrap();
        if let Some((at, body)) = cache.get(url) {
            let age = at.elapsed().as_secs();
            if age < CACHE_TTL_SECS {
                return Ok((body.clone(), false, age));
            }
        }
    }
    match curl_text(url).await {
        Ok(body) => {
            app.cache
                .lock()
                .unwrap()
                .insert(url.to_string(), (Instant::now(), body.clone()));
            Ok((body, false, 0))
        }
        Err(e) => {
            let cache = app.cache.lock().unwrap();
            if let Some((at, body)) = cache.get(url) {
                return Ok((body.clone(), true, at.elapsed().as_secs()));
            }
            Err(e)
        }
    }
}

fn err(status: StatusCode, msg: impl Into<String>) -> Response {
    (status, Json(json!({"error": msg.into()}))).into_response()
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

// ---------- county routing table ----------
// query_type: official_address = 官方地址查詢系統; official_gis = 官方 GIS/申請系統;
// fee_query = 使用費/接管用戶查詢; county_gov = 無公開地址查詢（本次實測），洽縣市政府。
struct County {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    aliases: &'static [&'static str],
    authority_zh: &'static str,
    authority_en: &'static str,
    phone: &'static str,
    query_type: &'static str,
    query_url: &'static str,
    query_label_zh: &'static str,
    query_label_en: &'static str,
    gov_url: &'static str,
    steps_zh: &'static [&'static str],
    steps_en: &'static [&'static str],
    note_zh: &'static str,
    note_en: &'static str,
}

const GENERIC_STEPS_ZH: &[&str] = &[
    "先看自來水費帳單「污水下水道使用費」欄位：有收費通常代表已接管（部分縣市未開徵或事業用戶才收費，須再確認）。",
    "本次實測未找到該縣市公開免登入的門牌接管查詢系統；請至縣市政府官網搜尋「污水下水道 用戶接管」，或電洽主管機關並提供完整門牌地址查詢。",
    "詢問重點：是否已接管、是否屬公告可使用地區、附近管線是否已到達、預計施工期程、未接管應如何申請。",
];
const GENERIC_STEPS_EN: &[&str] = &[
    "Check the sewerage usage fee line on your water bill first: being charged usually means the property is connected (some counties do not levy it yet, or only charge business users, so confirm further).",
    "No public, login-free address lookup was found for this county in this check. Search the county government site for sewer connection, or call the authority with the full address.",
    "Ask: already connected? Inside an announced service area? Has the public sewer reached the street? Planned construction schedule? How to apply if not connected?",
];
const GENERIC_NOTE_ZH: &str =
    "無公開地址查詢系統（2026-12-25 實測）；連結為縣市政府官網，實際承辦單位以官網組織資訊為準。";
const GENERIC_NOTE_EN: &str =
    "No public address lookup found (checked 2026-12-25); link goes to the county government site. Confirm the responsible unit there.";

macro_rules! generic_county {
    ($id:expr, $zh:expr, $en:expr, $alias:expr, $gov:expr) => {
        County {
            id: $id,
            name_zh: $zh,
            name_en: $en,
            aliases: $alias,
            authority_zh: "縣市政府工務／水利主管單位",
            authority_en: "County/city public works or water resources unit",
            phone: "",
            query_type: "county_gov",
            query_url: $gov,
            query_label_zh: "縣市政府官網",
            query_label_en: "County/city government site",
            gov_url: $gov,
            steps_zh: GENERIC_STEPS_ZH,
            steps_en: GENERIC_STEPS_EN,
            note_zh: GENERIC_NOTE_ZH,
            note_en: GENERIC_NOTE_EN,
        }
    };
}

const COUNTIES: &[County] = &[
    County {
        id: "taipei",
        name_zh: "臺北市",
        name_en: "Taipei City",
        aliases: &["台北市", "臺北", "台北"],
        authority_zh: "臺北市政府工務局衛生下水道工程處（衛工處）",
        authority_en: "Sewerage Systems Office, Public Works Department, Taipei City Government",
        phone: "02-2597-3183 分機 188、189（接管申請分機 112、113、115、188）",
        query_type: "official_address",
        query_url: "https://ssowebmis.pwd.gov.taipei/Fee.aspx?apcode=Fee&lvl=1&itid=M_07",
        query_label_zh: "污水下水道圖資及使用費查詢",
        query_label_en: "Sewer map & usage-fee query",
        gov_url: "https://www.sso.gov.taipei/",
        steps_zh: &[
            "開啟官方「污水下水道圖資及使用費查詢」頁。",
            "輸入欲查詢地址，點選「查詢是否收費」；結果為「是」代表已完成污水接管並徵收使用費。",
            "如需周邊管線分布，點選頁面下方「查詢污水下水道管線圖」，於左方「定位」填入地址。",
            "未接管者可電洽衛工處申請用戶接管（分機 112、113、115、188）；符合資格之老舊建物另有化糞池廢除補助可詢問。",
        ],
        steps_en: &[
            "Open the official sewer map & usage-fee query page.",
            "Enter the address and choose the charged-or-not query; a yes result means the property is connected and billed.",
            "For nearby sewer lines, open the sewer pipe map link on that page and use the locate function with the address.",
            "If not connected, call the Sewerage Systems Office to apply; older buildings may qualify for a septic-tank removal subsidy.",
        ],
        note_zh: "2026-12-25 實測查詢頁與衛工處官網皆 200。舊網域 ssowebmis.sew.gov.taipei 實測不可達，已改列現行 pwd.gov.taipei 連結。",
        note_en: "Query page and office site both returned 200 on 2026-12-25. The old sew.gov.taipei host was unreachable; the current pwd.gov.taipei link is listed.",
    },
    County {
        id: "new-taipei",
        name_zh: "新北市",
        name_en: "New Taipei City",
        aliases: &["新北"],
        authority_zh: "新北市政府水利局（污水下水道計畫科／永和營運中心）",
        authority_en: "Water Resources Department, New Taipei City Government",
        phone: "0800-230-001（免付費）",
        query_type: "official_gis",
        query_url: "https://sewer.ntpc.gov.tw/swggis/Homelogin.aspx?ReturnUrl=%2fswggis%2fdefault.aspx",
        query_label_zh: "新北市污水下水道地理資訊系統（用戶接管查詢）",
        query_label_en: "New Taipei sewer GIS (household connection query)",
        gov_url: "https://www.wrs.ntpc.gov.tw/",
        steps_zh: &[
            "開啟新北市污水下水道地理資訊系統，進入「用戶接管查詢」。",
            "依系統指示輸入地址查詢是否接管／是否徵收使用費；系統可能要求登入或驗證，請依官方頁面辦理，本平台不代填、不繞驗證。",
            "也可先看水費單「污水下水道使用費」欄位，或撥 0800-230-001 由專人協助查詢。",
            "公告可使用地區以市府公告與 GIS 管線通水範圍為準；公告後未於期限內接管者依下水道法處理。",
        ],
        steps_en: &[
            "Open the New Taipei sewer GIS and go to the household connection query.",
            "Enter the address as instructed; the system may require sign-in or verification. Follow the official page — this portal never fills forms or bypasses checks.",
            "You can also check the sewerage fee line on your water bill, or call 0800-230-001 for staff assistance.",
            "Announced service areas follow city announcements and the GIS energized-pipe extent.",
        ],
        note_zh: "2026-12-25 實測 GIS 入口回 401（需登入），水利局官網 200；連結保留官方入口並標示需登入。",
        note_en: "GIS entry returned 401 (sign-in required) on 2026-12-25; department site returned 200. The official entry is kept and flagged.",
    },
    County {
        id: "taoyuan",
        name_zh: "桃園市",
        name_en: "Taoyuan City",
        aliases: &["桃園"],
        authority_zh: "桃園市政府水務局（污水企劃工程科／污水設施管理工程科）",
        authority_en: "Water Resources Bureau, Taoyuan City Government",
        phone: "03-303-3688（使用費疑問分機 3761；接管確認分機 3750）",
        query_type: "official_address",
        query_url: "https://sewergis.tycg.gov.tw/Map/PeopleMap",
        query_label_zh: "桃園市下水道雲端智慧管理系統（民眾查詢地圖）",
        query_label_en: "Taoyuan sewer cloud management system (public map)",
        gov_url: "https://wrb.tycg.gov.tw/",
        steps_zh: &[
            "開啟下水道雲端智慧管理系統民眾地圖，於「民眾功能快捷」進入「下水道建設成果查詢／用戶接管建設期程查詢」。",
            "輸入行政區、里別與住家地址，查詢附近已完工通水之公共污水管線與接管期程。",
            "使用費是否徵收可另至「污水使用費查詢與推廣宣導網」查詢，或看水費單欄位。",
            "圖資難以判讀門牌時，電洽水務局 03-303-3688 提供完整地址確認公告範圍與接管狀態。",
        ],
        steps_en: &[
            "Open the public map of the Taoyuan sewer cloud system and use the citizen shortcut for construction results / connection schedule query.",
            "Enter district, village and home address to see completed, energized public sewers nearby and the connection schedule.",
            "For fee status, use the sewerage fee query site or check your water bill.",
            "If the map is hard to read for your address, call 03-303-3688 with the full address.",
        ],
        note_zh: "2026-12-25 實測 PeopleMap、使用費查詢站與水務局官網皆 200。使用費查詢站：https://sewergis.tycg.gov.tw/SewerageChargeSite/",
        note_en: "Public map, fee query site and bureau site all returned 200 on 2026-12-25. Fee site: https://sewergis.tycg.gov.tw/SewerageChargeSite/",
    },
    County {
        id: "taichung",
        name_zh: "臺中市",
        name_en: "Taichung City",
        aliases: &["台中市", "臺中", "台中"],
        authority_zh: "臺中市政府水利局",
        authority_en: "Water Resources Bureau, Taichung City Government",
        phone: "0800-530-053（污水用戶接管諮詢專線）；04-2228-9111",
        query_type: "official_gis",
        query_url: "https://tcswg.taichung.gov.tw/BCApply/Info",
        query_label_zh: "臺中市用戶排水設備線上申請系統（相關資訊／門牌查詢說明）",
        query_label_en: "Taichung household drainage online application system (info)",
        gov_url: "https://www.wrs.taichung.gov.tw/",
        steps_zh: &[
            "開啟用戶排水設備線上申請系統「相關資訊」，查看「污水下水道主次幹管建設成果」說明：可依門牌查詢用戶是否接管，或依門牌、地籍查詢公告特定區與工程範圍。",
            "依系統指引輸入門牌地址查詢鄰近用戶接管工程進度與規劃。",
            "接管諮詢、申請與評估可撥免付費專線 0800-530-053（週一至週五 8:00–17:00）。",
            "公告使用地區內應於公告開始使用日起 6 個月內完成接管；獎勵期間外部管線多由水利局免費代辦，後巷空間不足須自行改善。",
        ],
        steps_en: &[
            "Open the info page of the household drainage application system; its construction-results service checks connection by address, or announced areas and work extents by address/cadastre.",
            "Follow the system guide and enter the address to see nearby connection works and plans.",
            "For advice, application and assessment call 0800-530-053 (Mon–Fri 08:00–17:00).",
            "Inside announced areas, connection is due within 6 months of the announced start date; during the incentive period the bureau usually builds external pipes free of charge.",
        ],
        note_zh: "2026-12-25 實測 BCApply 與水利局官網 200；舊「汙水接管即時查詢平台」連結 tcswg…/Web/GisJs/map/ 實測 404，未列入。",
        note_en: "Application system and bureau site returned 200 on 2026-12-25; the old GisJs map link returned 404 and is not listed.",
    },
    County {
        id: "tainan",
        name_zh: "臺南市",
        name_en: "Tainan City",
        aliases: &["台南市", "臺南", "台南"],
        authority_zh: "臺南市政府水利局",
        authority_en: "Water Resources Bureau, Tainan City Government",
        phone: "06-298-6672 分機 7679",
        query_type: "official_gis",
        query_url: "https://sewergis.tainan.gov.tw/Index.aspx",
        query_label_zh: "臺南市污水下水道地理資訊系統",
        query_label_en: "Tainan sewer GIS",
        gov_url: "https://sewergis.tainan.gov.tw/",
        steps_zh: &[
            "開啟臺南市污水下水道地理資訊系統。",
            "以線上查詢確認用戶接管區域、是否為污水下水道用戶，以及周邊管線通水情形；「污水管渠查詢」可輸入基地資訊由水利局線上回覆。",
            "用戶排水設備申請、審查與合格證核發可在系統線上申辦（部分功能需憑證驗證，依官方頁面辦理）。",
            "無法判讀時電洽水利局 06-298-6672 分機 7679 提供地址查詢。",
        ],
        steps_en: &[
            "Open the Tainan sewer GIS.",
            "Use the online query to check connection areas, user status and nearby energized pipes; the sewer channel query accepts site details for an online bureau reply.",
            "Household drainage applications, review and certificates can be handled online (some functions need certificate sign-in).",
            "Call 06-298-6672 ext. 7679 with the address if the result is unclear.",
        ],
        note_zh: "2026-12-25 實測 GIS 首頁與 Index 頁皆 200。",
        note_en: "GIS home and index pages both returned 200 on 2026-12-25.",
    },
    County {
        id: "kaohsiung",
        name_zh: "高雄市",
        name_en: "Kaohsiung City",
        aliases: &["高雄"],
        authority_zh: "高雄市政府水利局",
        authority_en: "Water Resources Bureau, Kaohsiung City Government",
        phone: "(07)799-5678 分機 2244、2245、2289",
        query_type: "fee_query",
        query_url: "https://sewergis.kcg.gov.tw/",
        query_label_zh: "高雄市污水下水道使用費便民服務網站（查詢是否為接管用戶）",
        query_label_en: "Kaohsiung sewerage fee service site (connection user query)",
        gov_url: "https://wrb.kcg.gov.tw/",
        steps_zh: &[
            "開啟污水下水道使用費便民服務網站，進入「查詢是否為接管用戶」查看該戶使用費費率與接管狀態。",
            "也可查看自來水費帳單是否有「污水下水道使用費」欄位（部分接管者半價）。",
            "巷口有污水工程不等於該戶已接管；買賣房屋等重要判斷請以官方查詢或水利局確認為準。",
            "疑問電洽水利局 (07)799-5678 分機 2244、2245、2289。",
        ],
        steps_en: &[
            "Open the sewerage fee service site and use the connection-user query to see the fee rate and status for the property.",
            "You can also check the sewerage fee line on the water bill (partial connections are charged half).",
            "Sewer works in the lane do not prove a given house is connected; for purchases, rely on the official query or bureau confirmation.",
            "Call (07)799-5678 ext. 2244, 2245 or 2289 with questions.",
        ],
        note_zh: "2026-12-25 實測 https 使用費站與水利局官網皆 200（http 版不可達，已列 https）。",
        note_en: "HTTPS fee site and bureau site returned 200 on 2026-12-25 (HTTP version unreachable; HTTPS listed).",
    },
    generic_county!("keelung", "基隆市", "Keelung City", &["基隆"], "https://www.klcg.gov.tw/"),
    generic_county!("hsinchu-county", "新竹縣", "Hsinchu County", &[], "https://www.hchg.gov.tw/"),
    generic_county!("hsinchu-city", "新竹市", "Hsinchu City", &[], "https://www.hccg.gov.tw/"),
    generic_county!("miaoli", "苗栗縣", "Miaoli County", &["苗栗"], "https://www.miaoli.gov.tw/"),
    generic_county!("changhua", "彰化縣", "Changhua County", &["彰化"], "https://www.changhua.gov.tw/"),
    generic_county!("nantou", "南投縣", "Nantou County", &["南投"], "https://www.nantou.gov.tw/"),
    generic_county!("yunlin", "雲林縣", "Yunlin County", &["雲林"], "https://www.yunlin.gov.tw/"),
    County {
        id: "chiayi-county",
        name_zh: "嘉義縣",
        name_en: "Chiayi County",
        aliases: &[],
        authority_zh: "嘉義縣政府水利／工務主管單位",
        authority_en: "Chiayi County Government water/public works unit",
        phone: "",
        query_type: "county_gov",
        query_url: "",
        query_label_zh: "嘉義縣政府（官網實測不可達，請以電話或親洽）",
        query_label_en: "Chiayi County Government (site unreachable in check; call or visit)",
        gov_url: "",
        steps_zh: GENERIC_STEPS_ZH,
        steps_en: GENERIC_STEPS_EN,
        note_zh: "2026-12-25 實測嘉義縣政府官網（www.cyhg.gov.tw）不可達，故不列連結，避免死鏈；請以縣府總機或 1999 轉接承辦單位。",
        note_en: "Chiayi County Government site was unreachable on 2026-12-25, so no link is listed to avoid a dead link; call the county switchboard or 1999.",
    },
    generic_county!("chiayi-city", "嘉義市", "Chiayi City", &[], "https://www.chiayi.gov.tw/"),
    generic_county!("pingtung", "屏東縣", "Pingtung County", &["屏東"], "https://www.pthg.gov.tw/"),
    generic_county!("yilan", "宜蘭縣", "Yilan County", &["宜蘭"], "https://www.e-land.gov.tw/"),
    generic_county!("hualien", "花蓮縣", "Hualien County", &["花蓮"], "https://www.hl.gov.tw/"),
    generic_county!("taitung", "臺東縣", "Taitung County", &["台東縣", "臺東", "台東"], "https://www.taitung.gov.tw/"),
    generic_county!("penghu", "澎湖縣", "Penghu County", &["澎湖"], "https://www.penghu.gov.tw/"),
    generic_county!("kinmen", "金門縣", "Kinmen County", &["金門"], "https://www.kinmen.gov.tw/"),
    generic_county!("lienchiang", "連江縣", "Lienchiang County", &["連江", "馬祖"], "https://www.matsu.gov.tw/"),
];

fn county_json(c: &County) -> Value {
    json!({
        "id": c.id, "name_zh": c.name_zh, "name_en": c.name_en,
        "authority_zh": c.authority_zh, "authority_en": c.authority_en,
        "phone": c.phone, "query_type": c.query_type,
        "query_url": c.query_url, "query_label_zh": c.query_label_zh,
        "query_label_en": c.query_label_en, "gov_url": c.gov_url,
        "steps_zh": c.steps_zh, "steps_en": c.steps_en,
        "note_zh": c.note_zh, "note_en": c.note_en,
    })
}

fn find_county(id: &str) -> Option<&'static County> {
    COUNTIES.iter().find(|c| c.id == id)
}

/// Route an address to a county by name/alias prefix match. This only picks
/// the responsible county portal; it never determines connection status.
fn route_address(address: &str) -> Option<&'static County> {
    let a = address.trim();
    // Longest name first so 新竹縣/新竹市 and 嘉義縣/嘉義市 win over aliases.
    let mut cands: Vec<(&County, &str)> = Vec::new();
    for c in COUNTIES {
        cands.push((c, c.name_zh));
        for al in c.aliases {
            cands.push((c, al));
        }
    }
    cands.sort_by_key(|(_, s)| std::cmp::Reverse(s.chars().count()));
    for (c, name) in cands {
        if a.contains(name) {
            return Some(c);
        }
    }
    None
}

// ---------- unified status taxonomy ----------
fn statuses() -> Value {
    json!([
        {"code":"connected","name_zh":"已接管","name_en":"Connected",
         "definition_zh":"住戶排水已聯接公共污水下水道並通水使用，通常開始徵收污水下水道使用費。",
         "definition_en":"Household drainage is connected to the public sewer and in use; the sewerage usage fee is normally levied.",
         "evidence_zh":"水費單有「污水下水道使用費」欄位金額；官方查詢結果為已接管／收費；接管竣工或合格證文件。",
         "evidence_en":"Sewerage fee charged on the water bill; official query shows connected/charged; completion or certificate documents.",
         "next_zh":"保留繳費與竣工文件；化糞池應依規定廢除或改設，避免雨污錯接。",
         "next_en":"Keep billing and completion records; decommission the septic tank as required and avoid storm/sewage cross-connections."},
        {"code":"partial","name_zh":"部分接管","name_en":"Partially connected",
         "definition_zh":"僅部分排水（如廁所）接入公共污水下水道，廚房、浴室等仍排入化糞池或側溝；高雄等地部分接管使用費半價。",
         "definition_en":"Only part of the drainage (e.g. toilet) reaches the public sewer while kitchen/bathroom flows still go to a septic tank or ditch; some cities charge half fee.",
         "evidence_zh":"官方查詢標示部分接管或半價費率；現場試水確認各排水口去向。",
         "evidence_en":"Official query shows partial status or half-rate fee; on-site dye/flow test of each outlet.",
         "next_zh":"洽主管機關安排釐清與改善，將全部生活污水接入。",
         "next_en":"Ask the authority to inspect and complete the remaining connections."},
        {"code":"announced","name_zh":"公告可使用","name_en":"Announced service area",
         "definition_zh":"公共污水下水道已公告開始使用（下水道法第 19 條），管線已到達可接管，但該戶可能尚未聯接；用戶應於公告開始使用日起 6 個月內完成聯接（施行細則第 17 條）。",
         "definition_en":"The public sewer has been officially announced as in service (Sewerage Act Art. 19) and pipes are available, but the household may not yet be connected; connection is due within 6 months of the announced start date.",
         "evidence_zh":"縣市政府公告可使用地區範圍與日期；官方 GIS 顯示管線已通水到達。",
         "evidence_en":"City announcement of service area and start date; official GIS shows energized pipes reaching the property.",
         "next_zh":"儘速申請接管；逾期未接管得依下水道法第 32 條處 1 萬至 10 萬元罰鍰並限期改善。",
         "next_en":"Apply promptly; late connection may incur a NT$10,000–100,000 fine under Art. 32 with a deadline to comply."},
        {"code":"under_construction","name_zh":"施工中","name_en":"Under construction",
         "definition_zh":"該地區用戶接管工程進行中（主次幹管、巷弄連接管或逐戶接管施工），尚未公告可使用或尚未輪到該戶。",
         "definition_en":"Connection works are in progress in the area (trunk/branch/lane pipes or house-by-house works); service not yet announced or this household not yet reached.",
         "evidence_zh":"官方建設期程查詢顯示施工範圍與期程；施工說明會、會勘通知。",
         "evidence_en":"Official schedule query showing work extent and dates; construction briefings or site-survey notices.",
         "next_zh":"配合會勘、預留後巷施工空間（常見單側 ≥75 公分、雙側 ≥150 公分，以各縣市規定為準）。",
         "next_en":"Cooperate with surveys and keep rear-lane work space clear (commonly ≥75 cm single-side, ≥150 cm double-side; local rules prevail)."},
        {"code":"planned","name_zh":"規劃中","name_en":"Planned",
         "definition_zh":"已納入污水下水道系統規劃或實施計畫範圍，但管線尚未施工到達，尚無確定接管日期。",
         "definition_en":"Included in a sewer system plan or implementation program, but pipes have not been built to the property and no firm date exists.",
         "evidence_zh":"官方規劃範圍圖、實施計畫或建設期程查詢標示規劃階段。",
         "evidence_en":"Official planning extent maps, implementation plans, or schedule queries showing the planning stage.",
         "next_zh":"新建或改建時預留接管口與切換裝置；定期查詢期程更新。",
         "next_en":"Reserve a connection stub/switch device in new or renovated buildings; re-check the schedule periodically."},
        {"code":"not_planned","name_zh":"未規劃","name_en":"Not planned",
         "definition_zh":"不在現行公共污水下水道規劃範圍內，短期內無公共管線到達；多以建築物污水處理設施或化糞池處理。",
         "definition_en":"Outside current public sewer planning extents with no public pipe expected soon; wastewater is handled by building treatment facilities or septic tanks.",
         "evidence_zh":"官方查詢或主管機關回覆不在規劃／公告範圍。",
         "evidence_en":"Official query or authority reply stating the property is outside planned/announced extents.",
         "next_zh":"維持化糞池定期清理或建築物污水設施正常運轉；開發行為另依環評與水污染防治規定辦理。",
         "next_en":"Maintain septic-tank desludging or building treatment operation; developments follow EIA and water-pollution rules separately."},
        {"code":"ask_authority","name_zh":"洽主管機關","name_en":"Ask the authority",
         "definition_zh":"資料不足、圖資難以判讀門牌、社區共用排放口、事業用戶或有爭議時，無法由公開資訊判定，須由主管機關依門牌查核。",
         "definition_en":"Public information is insufficient or ambiguous (unclear map, shared community outlet, business user, dispute); the authority must check by address.",
         "evidence_zh":"官方查詢無結果或結果矛盾；水費單與現場狀況不一致。",
         "evidence_en":"Official query returns nothing or conflicts with the water bill / on-site condition.",
         "next_zh":"備妥完整門牌、水號與水費單，電洽該縣市主管機關（見查詢入口聯絡方式）請求查核，重要交易請取得書面回覆。",
         "next_en":"Prepare the full address, water account number and bill, and ask the county authority to verify; get a written reply for important transactions."},
    ])
}

// ---------- coverage dataset (data.gov.tw 26815) ----------
#[derive(Clone, Debug)]
struct CoverageRow {
    city: String,
    public_sewer: f64,
    specialized: f64,
    building: f64,
    total: f64,
    year_roc: i64,
}

fn parse_coverage(text: &str) -> Result<Vec<CoverageRow>, String> {
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || i == 0 {
            continue;
        }
        let sep = if line.contains('\t') { '\t' } else { ',' };
        let f: Vec<&str> = line.split(sep).collect();
        if f.len() < 6 {
            continue;
        }
        let num = |s: &str| s.trim().parse::<f64>().unwrap_or(0.0);
        rows.push(CoverageRow {
            city: f[0].trim().to_string(),
            public_sewer: num(f[1]),
            specialized: num(f[2]),
            building: num(f[3]),
            total: num(f[4]),
            year_roc: f[5].trim().parse().unwrap_or(0),
        });
    }
    if rows.is_empty() {
        return Err("coverage dataset parsed to zero rows".into());
    }
    Ok(rows)
}

fn city_en(zh: &str) -> &'static str {
    match zh {
        "新北市" => "New Taipei City",
        "台北市" | "臺北市" => "Taipei City",
        "桃園市" => "Taoyuan City",
        "台中市" | "臺中市" => "Taichung City",
        "台南市" | "臺南市" => "Tainan City",
        "高雄市" => "Kaohsiung City",
        "臺灣省" => "Taiwan Province (aggregate)",
        "宜蘭縣" => "Yilan County",
        "新竹縣" => "Hsinchu County",
        "苗栗縣" => "Miaoli County",
        "彰化縣" => "Changhua County",
        "南投縣" => "Nantou County",
        "雲林縣" => "Yunlin County",
        "嘉義縣" => "Chiayi County",
        "屏東縣" => "Pingtung County",
        "台東縣" | "臺東縣" => "Taitung County",
        "花蓮縣" => "Hualien County",
        "澎湖縣" => "Penghu County",
        "基隆市" => "Keelung City",
        "新竹市" => "Hsinchu City",
        "嘉義市" => "Chiayi City",
        "福建省" => "Fujian Province (aggregate)",
        "金門縣" => "Kinmen County",
        "連江縣" => "Lienchiang County",
        "全國" => "National total",
        _ => "Other",
    }
}

fn coverage_json(rows: &[CoverageRow], stale: bool, age: u64, source: &str) -> Value {
    let year_roc = rows.iter().map(|r| r.year_roc).max().unwrap_or(0);
    let is_agg = |c: &str| matches!(c, "全國" | "臺灣省" | "福建省");
    let mut counties: Vec<&CoverageRow> = rows.iter().filter(|r| !is_agg(&r.city)).collect();
    counties.sort_by(|a, b| b.public_sewer.partial_cmp(&a.public_sewer).unwrap());
    let national = rows.iter().find(|r| r.city == "全國");
    let row_json = |r: &CoverageRow| {
        json!({
            "city_zh": r.city, "city_en": city_en(&r.city),
            "public_sewer_pct": r.public_sewer, "specialized_pct": r.specialized,
            "building_facilities_pct": r.building, "total_treatment_pct": r.total,
            "year_roc": r.year_roc, "year_ce": r.year_roc + 1911,
            "gap_to_national_pp": national.map(|n| round2(r.public_sewer - n.public_sewer)),
        })
    };
    let below10 = counties.iter().filter(|r| r.public_sewer < 10.0).count();
    let median = if counties.is_empty() {
        0.0
    } else {
        let mut v: Vec<f64> = counties.iter().map(|r| r.public_sewer).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let m = v.len() / 2;
        if v.len() % 2 == 1 { v[m] } else { round2((v[m - 1] + v[m]) / 2.0) }
    };
    json!({
        "dataset": "data.gov.tw dataset 26815 (NLMA sewer connection coverage)",
        "year_roc": year_roc, "year_ce": year_roc + 1911,
        "stale": stale, "cache_age_secs": age, "source": source,
        "national": national.map(row_json),
        "aggregates": rows.iter().filter(|r| is_agg(&r.city)).map(row_json).collect::<Vec<_>>(),
        "counties": counties.iter().map(|r| row_json(r)).collect::<Vec<_>>(),
        "county_count": counties.len(),
        "below_10pct_count": below10,
        "median_public_sewer_pct": median,
        "highest": counties.first().map(|r| row_json(r)),
        "lowest": counties.last().map(|r| row_json(r)),
        "definition_warning_zh": "本表為開放資料集原值（民國 113 年）。其公共污水下水道普及率定義/分母與國土管理署月統計表之「接管戶數普及率」不同（例：本表臺北市 100、桃園市 5.44；月統計表 113 年底臺北 88.20、桃園約 27），請勿直接混用或排名比較，定義以國土署統計表為準。",
        "definition_warning_en": "Values are reproduced as published in the open dataset (ROC 113 / 2024). Its public-sewer coverage definition/denominator differs from the NLMA monthly household-connection rate (e.g. Taipei 100 and Taoyuan 5.44 here vs about 88.20 and 27 in the monthly table for end-2024). Do not mix or rank across definitions; the NLMA statistical table prevails.",
    })
}

async fn load_coverage(app: &App) -> (Vec<CoverageRow>, bool, u64, &'static str) {
    match fetch_cached(app, URL_COVERAGE).await {
        Ok((body, stale, age)) => match parse_coverage(&body) {
            Ok(rows) => (rows, stale, age, "live"),
            Err(_) => (
                parse_coverage(SNAPSHOT_TSV).unwrap(),
                true,
                age,
                "embedded_snapshot_parse_fallback",
            ),
        },
        Err(_) => (
            parse_coverage(SNAPSHOT_TSV).unwrap(),
            true,
            0,
            "embedded_snapshot_2026-12-25",
        ),
    }
}

// ---------- CSV / GeoJSON construction-scope import demo ----------
fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_q = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(ch) = chars.next() {
        if in_q {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_q = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' => in_q = true,
                ',' => {
                    cur.push(std::mem::take(&mut field));
                }
                '\n' => {
                    cur.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut cur));
                }
                '\r' => {}
                _ => field.push(ch),
            }
        }
    }
    if !field.is_empty() || !cur.is_empty() {
        cur.push(field);
        rows.push(cur);
    }
    rows.into_iter().filter(|r| r.iter().any(|c| !c.trim().is_empty())).collect()
}

fn is_personal_col(h: &str) -> bool {
    let h = h.to_lowercase();
    [
        "姓名", "權利人", "身分證", "身份證", "電話", "手機", "地址", "門牌", "email",
        "e-mail", "name", "phone", "address", "id_number", "national_id",
    ]
    .iter()
    .any(|k| h.contains(k))
}

fn normalize_status(s: &str) -> &'static str {
    let s = s.trim().to_lowercase();
    match s.as_str() {
        "connected" | "已接管" => "connected",
        "partial" | "部分接管" => "partial",
        "announced" | "公告可使用" | "公告" => "announced",
        "under_construction" | "construction" | "施工中" | "施工" => "under_construction",
        "planned" | "規劃中" | "規劃" => "planned",
        "not_planned" | "未規劃" => "not_planned",
        _ => "ask_authority",
    }
}

#[derive(Default)]
struct ScopeRow {
    county: String,
    district: String,
    status: &'static str,
    start: String,
    end: String,
    households: f64,
}

fn aggregate_scope(rows: Vec<ScopeRow>, dropped: Vec<String>, geom_types: BTreeMap<String, usize>) -> Value {
    let mut by_status: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
    let mut by_county: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    let mut total_hh = 0.0;
    for r in &rows {
        let e = by_status.entry(r.status).or_default();
        e.0 += 1;
        e.1 += r.households;
        let e = by_county.entry(r.county.clone()).or_default();
        e.0 += 1;
        e.1 += r.households;
        total_hh += r.households;
    }
    let mut sorted: Vec<&ScopeRow> = rows.iter().collect();
    sorted.sort_by(|a, b| a.start.cmp(&b.start));
    json!({
        "rows_used": rows.len(),
        "total_households": round2(total_hh),
        "by_status": by_status.iter().map(|(k,(n,hh))| json!({"status":k,"count":n,"households":round2(*hh)})).collect::<Vec<_>>(),
        "by_county": by_county.iter().map(|(k,(n,hh))| json!({"county":k,"count":n,"households":round2(*hh)})).collect::<Vec<_>>(),
        "geometry_types": geom_types,
        "dropped_personal_columns": dropped,
        "preview": sorted.iter().take(50).map(|r| json!({
            "county": r.county, "district": r.district, "status": r.status,
            "start": r.start, "end": r.end, "households": r.households,
        })).collect::<Vec<_>>(),
        "note_zh": "匯入示範僅在本機解析彙總，不儲存、不上傳；個資欄位（姓名/電話/地址等）於匯入時即捨棄。狀態未對應統一分類者歸入「洽主管機關」。",
        "note_en": "Import demo parses locally in memory only; nothing is stored or uploaded. Personal columns (name/phone/address etc.) are dropped on import. Unmapped statuses fall into ask_authority.",
    })
}

fn import_csv_scope(text: &str) -> Result<Value, String> {
    let rows = parse_csv(text);
    if rows.len() < 2 {
        return Err("CSV needs a header row and at least one data row".into());
    }
    let header: Vec<String> = rows[0].iter().map(|h| h.trim().to_lowercase()).collect();
    let find = |keys: &[&str]| header.iter().position(|h| keys.iter().any(|k| h.contains(k)));
    let i_county = find(&["county", "縣市"]).ok_or("missing county/縣市 column")?;
    let i_status = find(&["status", "狀態"]).ok_or("missing status/狀態 column")?;
    let i_district = find(&["district", "區", "鄉鎮"]);
    let i_start = find(&["start", "開始", "起"]);
    let i_end = find(&["end", "結束", "訖", "完成"]);
    let i_hh = find(&["household", "戶數", "戶"]);
    let dropped: Vec<String> = rows[0]
        .iter()
        .filter(|h| is_personal_col(h))
        .cloned()
        .collect();
    let mut out = Vec::new();
    for r in &rows[1..] {
        let get = |i: Option<usize>| {
            i.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default()
        };
        out.push(ScopeRow {
            county: get(Some(i_county)),
            district: get(i_district),
            status: normalize_status(&get(Some(i_status))),
            start: get(i_start),
            end: get(i_end),
            households: get(i_hh).replace(',', "").parse().unwrap_or(0.0),
        });
    }
    Ok(aggregate_scope(out, dropped, BTreeMap::new()))
}

fn import_geojson_scope(text: &str) -> Result<Value, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("invalid GeoJSON: {e}"))?;
    let feats = v["features"]
        .as_array()
        .ok_or("GeoJSON must be a FeatureCollection with features[]")?;
    let mut dropped: Vec<String> = Vec::new();
    let mut geom_types: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for f in feats {
        let gtype = f["geometry"]["type"].as_str().unwrap_or("None").to_string();
        *geom_types.entry(gtype).or_default() += 1;
        let p = &f["properties"];
        if let Some(obj) = p.as_object() {
            for k in obj.keys() {
                if is_personal_col(k) && !dropped.contains(k) {
                    dropped.push(k.clone());
                }
            }
        }
        let s = |keys: &[&str]| {
            keys.iter()
                .find_map(|k| p[*k].as_str().map(|x| x.to_string()))
                .unwrap_or_default()
        };
        let hh = ["households", "戶數"]
            .iter()
            .find_map(|k| p[*k].as_f64().or_else(|| p[*k].as_str().and_then(|x| x.parse().ok())))
            .unwrap_or(0.0);
        out.push(ScopeRow {
            county: s(&["county", "縣市"]),
            district: s(&["district", "區"]),
            status: normalize_status(&s(&["status", "狀態"])),
            start: s(&["start", "開始"]),
            end: s(&["end", "結束"]),
            households: hh,
        });
    }
    if out.is_empty() {
        return Err("GeoJSON features[] is empty".into());
    }
    Ok(aggregate_scope(out, dropped, geom_types))
}

const SAMPLE_CSV: &str = "county,district,status,start,end,households,note\n\
桃園市,桃園區,under_construction,2026-03-01,2027-06-30,1200,示範資料非官方期程\n\
桃園市,中壢區,announced,2025-09-01,2026-03-01,850,示範資料\n\
臺北市,士林區,connected,2024-01-01,2024-12-31,2300,示範資料\n\
臺中市,太平區,planned,2027-01-01,2029-12-31,3000,示範資料\n\
彰化縣,彰化市,not_planned,,,0,示範資料\n";

const SAMPLE_GEOJSON: &str = r#"{"type":"FeatureCollection","features":[
{"type":"Feature","geometry":{"type":"Polygon","coordinates":[[[121.30,25.00],[121.32,25.00],[121.32,25.02],[121.30,25.02],[121.30,25.00]]]},"properties":{"county":"桃園市","district":"桃園區","status":"under_construction","start":"2026-03-01","end":"2027-06-30","households":1200}},
{"type":"Feature","geometry":{"type":"Point","coordinates":[120.68,24.14]},"properties":{"county":"臺中市","district":"太平區","status":"planned","start":"2027-01-01","end":"2029-12-31","households":3000}}
]}"#;

// ---------- handlers ----------
async fn health() -> Json<Value> {
    Json(json!({"status":"ok","service":"taiwan-sewer-connection","version":"1.0.0","port":8915}))
}

async fn sources() -> Json<Value> {
    Json(json!({
        "checked_on": "2026-12-25",
        "connected": [
            {"name_zh":"污水下水道用戶接管普及率（國土管理署）","name_en":"Sewer connection coverage (NLMA)",
             "url":"https://data.gov.tw/dataset/26815","api":"/api/coverage",
             "result_zh":"免金鑰，CSV/TSV 下載實測 200，民國 113 年 25 列（含全國/臺灣省/福建省）；定義與月統計表不同，已標示警告。",
             "result_en":"No key; CSV/TSV download verified 200, ROC 113, 25 rows incl. aggregates; definition differs from the monthly table, warning shown."},
            {"name_zh":"六都官方查詢系統","name_en":"Six special-municipality official query systems",
             "url":"/api/counties","api":"/api/counties",
             "result_zh":"臺北/桃園/臺中/臺南/高雄查詢頁實測 200；新北 GIS 401 需登入已標示；臺中舊 GisJs 連結 404 已改列現行系統。",
             "result_en":"Taipei/Taoyuan/Taichung/Tainan/Kaohsiung query pages verified 200; New Taipei GIS 401 sign-in flagged; old Taichung GisJs 404 replaced."},
        ],
        "links_only": [
            {"name_zh":"國土管理署全國污水下水道用戶接管普及率及整體污水處理率統計表","name_en":"NLMA national coverage statistical table",
             "url":"https://www.nlma.gov.tw/ch/titlelist/areapi/4739",
             "result_zh":"實測 200（JS 殼頁，內容需瀏覽器渲染）；月統計定義以此表為準，本服務未爬取其內容。",
             "result_en":"Verified 200 (JS shell; needs browser rendering). Monthly definitions follow this table; its content is not scraped."},
            {"name_zh":"下水道用戶排水設備承裝商管理資訊系統","name_en":"Sewer household-drainage contractor management system",
             "url":"https://swmaker.nlma.gov.tw/",
             "result_zh":"實測 200；查詢合格承裝商時使用。",
             "result_en":"Verified 200; use to find licensed contractors."},
            {"name_zh":"臺北市資料大平臺（管線等開放資料集）","name_en":"Taipei open data platform (pipeline datasets)",
             "url":"https://data.taipei/",
             "result_zh":"實測 200；污水管線/人孔等資料集需於平臺逐筆下載或申請，未找到可直接串接之免金鑰圖層服務，故僅列入口。",
             "result_en":"Verified 200; sewer pipeline/manhole datasets require per-dataset download or application. No key-free layer service found, so only the portal is linked."},
        ],
        "not_connected": [
            {"name_zh":"全國門牌接管判定 API","name_en":"National address-level connection API",
             "result_zh":"不存在公開 API；各縣市查詢分散且部分需登入/驗證。本服務只做縣市路由，不假造判定、不爬蟲繞驗證。",
             "result_en":"No public API exists; county systems are separate and some need sign-in/verification. This portal only routes by county and never fabricates a determination or bypasses checks."},
            {"name_zh":"全國污水管線/施工位置圖層","name_en":"National sewer pipeline / construction layer",
             "result_zh":"未找到可免金鑰直接串接之全國 GeoJSON/WMS；已開放者多為縣市 GIS 查詢頁（見查詢入口），故不內建假圖層，改提供 CSV/GeoJSON 匯入示範。",
             "result_en":"No key-free national GeoJSON/WMS found; open data is mostly county GIS pages (see portal). No fake layer is built in; a CSV/GeoJSON import demo is provided instead."},
            {"name_zh":"其餘 16 縣市地址查詢","name_en":"Address lookup for the other 16 counties/cities",
             "result_zh":"本次實測未找到公開免登入門牌查詢；列縣市政府官網（嘉義縣官網實測不可達，不列連結）與通用步驟，洽主管機關查核。",
             "result_en":"No public login-free address lookup found in this check; county government sites are listed (Chiayi County site unreachable, no link) with generic steps."},
        ],
    }))
}

async fn counties() -> Json<Value> {
    Json(json!({
        "count": COUNTIES.len(),
        "checked_on": "2026-12-25",
        "disclaimer_zh": "本平台為非官方查詢入口整合，僅依縣市導向官方系統；接管狀態以官方查詢結果與主管機關查核為準，非官方證明。",
        "disclaimer_en": "Unofficial portal integration that only routes by county to official systems. Connection status follows official query results and authority verification; this is not an official certificate.",
        "counties": COUNTIES.iter().map(county_json).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
struct RouteQuery {
    address: Option<String>,
    county: Option<String>,
}

async fn route(Query(q): Query<RouteQuery>) -> Response {
    let found = if let Some(id) = &q.county {
        find_county(id)
    } else if let Some(addr) = &q.address {
        route_address(addr)
    } else {
        None
    };
    match found {
        Some(c) => Json(json!({
            "matched": true,
            "county": county_json(c),
            "determination": null,
            "disclaimer_zh": "地址路由僅判定主管縣市，不判定是否接管；請至官方查詢系統輸入完整地址，或洽主管機關查核。本結果非官方證明。",
            "disclaimer_en": "Address routing only identifies the responsible county; it does not determine connection status. Enter the full address in the official system or ask the authority. This is not an official certificate.",
        }))
        .into_response(),
        None => Json(json!({
            "matched": false,
            "county": null,
            "determination": null,
            "disclaimer_zh": "無法由地址辨識縣市（請包含縣市名稱，如「桃園市…」），或直接點選縣市。接管狀態須至官方系統查詢。",
            "disclaimer_en": "County could not be identified from the address (include the county/city name), or pick a county directly. Status must be checked in the official system.",
        }))
        .into_response(),
    }
}

async fn coverage(State(app): State<App>) -> Json<Value> {
    let (rows, stale, age, source) = load_coverage(&app).await;
    Json(coverage_json(&rows, stale, age, source))
}

async fn statuses_handler() -> Json<Value> {
    Json(json!({"statuses": statuses()}))
}

#[derive(Deserialize)]
struct ExportQuery {
    dataset: Option<String>,
}

async fn export_csv(State(app): State<App>, Query(q): Query<ExportQuery>) -> Response {
    let dataset = q.dataset.as_deref().unwrap_or("coverage");
    let mut out = String::from("\u{feff}");
    match dataset {
        "counties" => {
            out.push_str("# taiwan-sewer-connection county routing, checked 2026-12-25, unofficial portal\n");
            out.push_str("id,name_zh,name_en,query_type,query_url,authority_zh,phone\n");
            for c in COUNTIES {
                let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
                out.push_str(&format!(
                    "{},{},{},{},{},{},{}\n",
                    c.id,
                    esc(c.name_zh),
                    esc(c.name_en),
                    c.query_type,
                    esc(c.query_url),
                    esc(c.authority_zh),
                    esc(c.phone)
                ));
            }
        }
        _ => {
            let (rows, stale, _, source) = load_coverage(&app).await;
            out.push_str(&format!(
                "# data.gov.tw 26815 sewer coverage, source={source} stale={stale}, definition differs from NLMA monthly table\n"
            ));
            out.push_str("city_zh,city_en,public_sewer_pct,specialized_pct,building_facilities_pct,total_treatment_pct,year_roc,year_ce\n");
            for r in &rows {
                out.push_str(&format!(
                    "{},{},{},{},{},{},{},{}\n",
                    r.city,
                    city_en(&r.city),
                    r.public_sewer,
                    r.specialized,
                    r.building,
                    r.total,
                    r.year_roc,
                    r.year_roc + 1911
                ));
            }
        }
    }
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"sewer-{dataset}.csv\""),
            ),
        ],
        out,
    )
        .into_response()
}

async fn import_scope(body: String) -> Response {
    let trimmed = body.trim_start();
    let result = if trimmed.starts_with('{') {
        import_geojson_scope(&body)
    } else {
        import_csv_scope(&body)
    };
    match result {
        Ok(v) => Json(v).into_response(),
        Err(e) => err(StatusCode::BAD_REQUEST, e),
    }
}

async fn sample_csv() -> Response {
    (
        [(header::CONTENT_TYPE, "text/csv; charset=utf-8")],
        SAMPLE_CSV,
    )
        .into_response()
}

async fn sample_geojson() -> Response {
    (
        [(header::CONTENT_TYPE, "application/geo+json; charset=utf-8")],
        SAMPLE_GEOJSON,
    )
        .into_response()
}

// ---------- idle exit + socket activation ----------
static LAST_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn idle_now_secs() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_secs()
}

async fn track_activity(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    next.run(req).await
}

fn spawn_idle_exit() {
    let timeout: u64 = std::env::var("IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    if timeout == 0 {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(timeout.min(5).max(1)));
        let last = LAST_ACTIVITY.load(std::sync::atomic::Ordering::Relaxed);
        if idle_now_secs().saturating_sub(last) >= timeout {
            println!("idle timeout ({timeout}s) reached, exiting");
            std::process::exit(0);
        }
    });
}

async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
    let listen_fds: i32 = std::env::var("LISTEN_FDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if listen_fds >= 1 {
        use std::os::unix::io::FromRawFd;
        // systemd passes the listening socket as fd 3.
        let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
        std_listener.set_nonblocking(true)?;
        tokio::net::TcpListener::from_std(std_listener)
    } else {
        tokio::net::TcpListener::bind(&addr).await
    }
}

#[tokio::main]
async fn main() {
    let app_state = App {
        cache: Arc::new(Mutex::new(HashMap::new())),
    };
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/sources", get(sources))
        .route("/api/counties", get(counties))
        .route("/api/route", get(route))
        .route("/api/coverage", get(coverage))
        .route("/api/statuses", get(statuses_handler))
        .route("/api/export.csv", get(export_csv))
        .route("/api/import", post(import_scope))
        .route("/api/sample.csv", get(sample_csv))
        .route("/api/sample.geojson", get(sample_geojson))
        .layer(axum::extract::DefaultBodyLimit::max(4 * 1024 * 1024))
        .with_state(app_state)
        .layer(axum::middleware::from_fn(track_activity));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8915);
    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{port}"));
    println!("taiwan-sewer-connection listening on http://{addr}");
    let listener = match make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    spawn_idle_exit();
    if let Err(e) = axum::serve(listener, app).await { eprintln!("error: server failed: {e}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counties_complete_and_links_checked() {
        assert_eq!(COUNTIES.len(), 22);
        // Chiayi County is the only entry without a link (site unreachable).
        let no_link: Vec<_> = COUNTIES.iter().filter(|c| c.query_url.is_empty()).collect();
        assert_eq!(no_link.len(), 1);
        assert_eq!(no_link[0].id, "chiayi-county");
        for c in COUNTIES {
            assert!(!c.steps_zh.is_empty() && !c.steps_en.is_empty());
            if !c.query_url.is_empty() {
                assert!(c.query_url.starts_with("https://"), "{}", c.id);
            }
        }
    }

    #[test]
    fn route_by_address() {
        assert_eq!(route_address("桃園市桃園區成功路一段32號").unwrap().id, "taoyuan");
        assert_eq!(route_address("台北市大安區").unwrap().id, "taipei");
        assert_eq!(route_address("新竹縣竹北市").unwrap().id, "hsinchu-county");
        assert_eq!(route_address("新竹市東區").unwrap().id, "hsinchu-city");
        assert_eq!(route_address("嘉義縣太保市").unwrap().id, "chiayi-county");
        assert!(route_address("成功路一段32號").is_none());
    }

    #[test]
    fn parse_coverage_snapshot() {
        let rows = parse_coverage(SNAPSHOT_TSV).unwrap();
        assert_eq!(rows.len(), 25);
        let v = coverage_json(&rows, true, 0, "test");
        assert_eq!(v["year_roc"], json!(113));
        assert_eq!(v["county_count"], json!(22));
        assert_eq!(v["national"]["public_sewer_pct"], json!(39.71));
        assert_eq!(v["highest"]["city_zh"], json!("台北市"));
        assert_eq!(v["below_10pct_count"], json!(8));
    }

    #[test]
    fn statuses_seven_categories() {
        let s = statuses();
        assert_eq!(s.as_array().unwrap().len(), 7);
        assert_eq!(normalize_status("施工中"), "under_construction");
        assert_eq!(normalize_status("unknown"), "ask_authority");
    }

    #[test]
    fn import_csv_drops_personal() {
        let csv = "county,district,status,start,end,households,姓名,電話\n\
                   桃園市,桃園區,施工中,2026-03-01,2027-06-30,1200,TESTPERSONA,TESTPHONEA\n\
                   臺北市,士林區,connected,2024-01-01,2024-12-31,2300,TESTPERSONB,TESTPHONEB\n";
        let out = import_csv_scope(csv).unwrap();
        assert_eq!(out["rows_used"], json!(2));
        assert_eq!(out["total_households"], json!(3500.0));
        assert_eq!(out["dropped_personal_columns"].as_array().unwrap().len(), 2);
        let text = out.to_string();
        for secret in ["TESTPERSONA", "TESTPHONEA", "TESTPERSONB"] {
            assert!(!text.contains(secret));
        }
    }

    #[test]
    fn import_geojson_sample() {
        let out = import_geojson_scope(SAMPLE_GEOJSON).unwrap();
        assert_eq!(out["rows_used"], json!(2));
        assert_eq!(out["geometry_types"]["Polygon"], json!(1));
        assert!(import_geojson_scope("{}").is_err());
        assert!(import_csv_scope("a,b\n1,2\n").is_err());
    }
}
