#!/usr/bin/env python3
"""Count independent groups of Thai gold points, the way E5 groups sites.

Data: Thailand DMR mineral occurrence points (dataset `minocc` on
data.dmr.go.th, Creative Commons Attribution), gold only, read on 2026-12-08:

  curl -G "https://gisportal.dmr.go.th/arcgis/rest/services/MINERAL/MIN_OCC/MapServer/0/query" \
    --data-urlencode "where=COMNAME_E LIKE '%old%' OR COM_SYMBOL='Au'" \
    --data-urlencode "outFields=*" --data-urlencode "outSR=4326" \
    --data-urlencode "f=geojson" -o tools/thailand/thai_gold.geojson

Points within 6 km are one centre; centres within 25 km are one group
(`MERGE_KM` in tools/peninsula/build.py, `LINK_KM` in peninsula.rs).
Zones are whole provinces, so every count is an upper bound: no point is
dropped for its deposit type.

Run: python3 tools/thailand/count_groups.py tools/thailand/thai_gold.geojson
"""
import json
import math
import sys

MERGE_KM, LINK_KM = 6.0, 25.0
ZONES = {
    "Sa Kaeo-Chanthaburi": ["สระแก้ว", "ปราจีนบุรี", "ฉะเชิงเทรา", "จันทบุรี", "ระยอง", "ตราด"],
    "Nan-Uttaradit (with Phrae)": ["น่าน", "อุตรดิตถ์", "แพร่"],
    "Inthanon (Chiang Mai, Lamphun, Mae Hong Son)": ["เชียงใหม่", "ลำพูน", "แม่ฮ่องสอน"],
}
# Every province that any candidate zone could claim, taken as one belt.
ALL = sorted({p for ps in ZONES.values() for p in ps} | {"ลำปาง", "สุโขทัย", "ตาก"})


def km(a, b):
    lat = math.radians((a[1] + b[1]) / 2)
    return math.hypot((a[0] - b[0]) * 111.32 * math.cos(lat), (a[1] - b[1]) * 110.57)


def centres(points):
    out = []
    for p in points:
        if all(km(p, c) > MERGE_KM for c in out):
            out.append(p)
    return out


def groups(points):
    parent = list(range(len(points)))

    def root(i):
        while parent[i] != i:
            i = parent[i]
        return i

    for i in range(len(points)):
        for j in range(i):
            if km(points[i], points[j]) < LINK_KM:
                parent[root(i)] = root(j)
    return len({root(i) for i in range(len(points))})


def main(path):
    pts = [(*f["geometry"]["coordinates"], f["properties"]["PROVINCE_T"])
           for f in json.load(open(path, encoding="utf-8"))["features"]]
    rows = list(ZONES.items()) + [("All candidate zones as one belt", ALL), ("All of Thailand, any type", None)]
    for name, provinces in rows:
        ps = [p for p in pts if provinces is None or p[2] in provinces]
        c = centres(ps)
        print(f"{name}: {len(ps)} points, {len(c)} centres, {groups(c)} groups")


if __name__ == "__main__":
    main(sys.argv[1])
