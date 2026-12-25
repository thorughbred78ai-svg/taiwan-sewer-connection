"""Query taiwan-sewer-connection (stdlib only).

Start the service first: cargo run --release  (http://127.0.0.1:8915)
Note: /api/route only identifies the responsible county; it never
determines whether an address is connected to the sewer.
"""
import json
import urllib.parse
import urllib.request

BASE = "http://127.0.0.1:8915"


def get(path):
    with urllib.request.urlopen(BASE + path, timeout=60) as r:
        return json.load(r)


addr = urllib.parse.quote("桃園市桃園區成功路一段32號")
route = get(f"/api/route?address={addr}")
print("county", route["county"]["name_zh"], route["county"]["query_url"])
print("determination", route["determination"])  # always None by design

cov = get("/api/coverage")
print("coverage year ROC", cov["year_roc"], "national public %",
      cov["national"]["public_sewer_pct"], "stale", cov["stale"])
for row in cov["counties"][:5]:
    print(row["city_zh"], row["public_sewer_pct"], row["total_treatment_pct"])
