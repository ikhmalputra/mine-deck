#!/usr/bin/env python3
"""Build the Peninsular Malaysia evidence grid from public data.

Every layer is real and public. Nothing is invented:

- Known gold sites: USGS "Compilation of Geospatial Data (GIS) for the Mineral
  Industries of Select Countries in the Indo-Pacific" (2024, doi:10.5066/P13YRCDU)
  and the USGS Mineral Resources Data System (MRDS). Public domain.
- Terrain: Copernicus DEM GLO-90 (ESA, free licence with attribution), read
  from the public AWS bucket copernicus-dem-90m.
- Magnetics: EMAG2v3 sea-level magnetic anomaly grid (NOAA NCEI, public domain).
- Geology: Generalized Geology of the World (Chorlton 2007, GSC Open File 5529)
  through the Macrostrat API (CC-BY 4.0).

Output: crates/app/data/peninsula.csv (one row per land cell) and
crates/app/data/peninsula_sites.csv (the labelled sites), plus SOURCES.md.

Run from the repository root with a Python that has numpy, rasterio, shapely,
pyogrio and geopandas:  python tools/peninsula/build.py DATA_DIR
DATA_DIR holds the downloads (see fetch.sh). The downloads are not committed.
"""
import csv
import json
import math
import os
import re
import sys
import time
import urllib.request

import numpy as np
import pyogrio
import rasterio
from rasterio.merge import merge
from rasterio.transform import rowcol
from shapely.geometry import Point, shape
from shapely.strtree import STRtree

# Region: the Peninsula, with the Central Belt's continuation into southern Thailand.
LON0, LON1, LAT0, LAT1 = 100.25, 104.5, 1.25, 6.75
CELL = 0.025  # degrees (about 2.8 km)
NX, NY = round((LON1 - LON0) / CELL), round((LAT1 - LAT0) / CELL)
OUT = os.path.join("crates", "app", "data")

# Malaysian ground only: the site lists cover Malaysia, so Sumatra (across the
# Strait of Malacca) and southern Thailand are left out rather than counted as
# barren. Both lines are approximate (a few km) and drawn by hand from the
# coastline and the border; they only decide which cells take part.
STRAIT = [(100.25, 3.2), (101.3, 2.45), (102.3, 1.75), (103.3, 1.2), (104.5, 1.2)]
BORDER = [(100.1, 6.7), (100.4, 6.5), (100.8, 6.1), (101.05, 5.75), (101.3, 5.8), (101.6, 5.9), (101.85, 5.8), (102.1, 6.25), (104.5, 6.25)]


def side(line, x, y):
    """Height of a polyline at x (lines run west to east)."""
    for (x0, y0), (x1, y1) in zip(line, line[1:]):
        if x <= x1:
            return y0 + (y1 - y0) * (max(x, x0) - x0) / (x1 - x0)
    return line[-1][1]


def malaysia(x, y):
    return side(STRAIT, x, y) < y < side(BORDER, x, y)


# Label corrections, each sourced in reports/Gold and REE prospectivity models.md
# (research_notes/Gold and REE prospectivity models/gold_training_labels.md).
DROP = {
    "Land in Padang Endau": "tenure parcel of one licence deal, not an occurrence",
    "Land in Penyabong": "tenure parcel of one licence deal, not an occurrence",
    "Land in Tenglu": "tenure parcel of one licence deal, not an occurrence",
    "Mersing": "tenure parcel of one licence deal, not an occurrence",
    "Tenggaroh Prospect": "tenure parcel of one licence deal, not an occurrence",
    "Mine in Lubuk Mandi": "placed 93 km from the mine; 'Mine in Marang' holds it",
    "Jelebu Tin Field": "a tin field with gold as a by-product",
    "Fortress Mengapur": "a copper skarn at about 0.18 g/t gold",
}
RENAME = {"Northern License Areas": "Tersang"}
# Listed first, so a stated location wins the merge over a USGS one nearby.
ADD = [dict(name="Selinsing", lon=101.7853, lat=4.2527, status="Producer",
            source="Monument Mining, Selinsing NI 43-101 (2019): 421500E 470500N, 4°15'N 101°47'10\"E")]
MERGE_KM = 6  # one label per centre; crates/app/src/peninsula.rs MERGE_KM matches


def gold_sites(data):
    """Gold sites inside the region: USGS Indo-Pacific layers, then MRDS."""
    gdb = os.path.join(data, "indopac", "INDOPAC_GIS.gdb")
    sites = []
    for layer in ["INDOPAC_Mineral_Development", "INDOPAC_Mineral_Exploration", "INDOPAC_Mineral_Facilities"]:
        df = pyogrio.read_dataframe(gdb, layer=layer, read_geometry=False)
        for _, r in df.iterrows():
            text = " ".join(str(r.get(c, "")) for c in ["DsgAttr01", "DsgAttr02"])
            if "Gold" not in text or "Refinery" in str(r["FeatureNam"]):
                continue
            lon, lat = float(r["Longitude"]), float(r["Latitude"])
            if LON0 <= lon <= LON1 and LAT0 <= lat <= LAT1:
                sites.append(dict(name=str(r["FeatureNam"]), lon=lon, lat=lat, status=str(r["LocOpStat"]),
                                  source="USGS Indo-Pacific 2024 (" + layer.split("_")[-1] + ", location " + str(r["LocConf"]) + ")"))
    # MRDS: only records whose first commodity is gold (tin fields that list
    # gold as a by-product are left out).
    gml = open(os.path.join(data, "mrds.gml")).read()
    for f in re.findall(r"<gml:featureMember>(.*?)</gml:featureMember>", gml, re.S):
        get = lambda t: (re.search(r"<ms:%s>(.*?)</ms:%s>" % (t, t), f, re.S) or [None, ""])[1].strip()
        codes = get("code_list").split()
        if not codes or codes[0] != "AU":
            continue
        # A site the 2024 compilation already holds (MRDS puts Penjom 140 km
        # away, near Kuantan; the compilation has it at the mine).
        if any(get("site_name").split()[0].lower() in t["name"].lower() for t in sites):
            continue
        lon, lat = map(float, re.search(r"<gml:Point.*?<gml:coordinates>(.*?)</gml:coordinates>", f, re.S).group(1).split(","))
        if LON0 <= lon <= LON1 and LAT0 <= lat <= LAT1:
            sites.append(dict(name=get("site_name"), lon=lon, lat=lat, status=get("dev_stat"), source="USGS MRDS " + get("dep_id")))
    return curate(sites)


def curate(sites):
    """Apply DROP, RENAME and ADD, then keep one site per centre: merge records
    within MERGE_KM, keeping the first (stated locations, then the 2024
    compilation, then MRDS)."""
    for s in sites:
        s["name"] = RENAME.get(s["name"].strip(), s["name"].strip())
    # Precise USGS locations (flag E) before rough ones (flag A, about 1 km), so
    # that a merge keeps, for example, the Penjom mine over a point 3.5 km away.
    sites = ADD + sorted((s for s in sites if s["name"] not in DROP), key=lambda s: "location E" not in s["source"])
    kept = []
    for s in sites:
        if malaysia(s["lon"], s["lat"]) and all(km(s, k) > MERGE_KM for k in kept):
            kept.append(s)
    return kept


def km(a, b):
    dx = (a["lon"] - b["lon"]) * 111.32 * math.cos(math.radians((a["lat"] + b["lat"]) / 2))
    return math.hypot(dx, (a["lat"] - b["lat"]) * 110.57)


def terrain(data):
    """Mean elevation, mean slope and relief (std of elevation) per cell."""
    paths = sorted(os.path.join(data, "dem", p) for p in os.listdir(os.path.join(data, "dem")) if p.endswith(".tif"))
    srcs = [rasterio.open(p) for p in paths]
    dem, tr = merge(srcs, bounds=(LON0, LAT0, LON1, LAT1), nodata=np.nan)
    dem = dem[0].astype(np.float64)
    res = tr.a  # degrees per pixel
    lat_c = LAT1 - (np.arange(dem.shape[0]) + 0.5) * (-tr.e)
    dx = res * 111320 * np.cos(np.radians(lat_c))[:, None]
    dy = -tr.e * 110570
    gy, gx = np.gradient(np.nan_to_num(dem, nan=0.0))
    slope = np.degrees(np.arctan(np.hypot(gx / dx, gy / dy)))
    k = round(CELL / res)
    h, w = NY * k, NX * k
    dem, slope = dem[:h, :w], slope[:h, :w]
    blk = lambda a: a.reshape(NY, k, NX, k).transpose(0, 2, 1, 3).reshape(NY, NX, k * k)
    D, S = blk(dem), blk(slope)
    land = np.mean(np.isfinite(D) & (D > 0), axis=2) > 0.5
    for jj in range(NY):
        for ii in range(NX):
            if land[jj, ii] and not malaysia(LON0 + (ii + 0.5) * CELL, LAT1 - (jj + 0.5) * CELL):
                land[jj, ii] = False
    with np.errstate(all="ignore"):
        return land, np.nanmean(D, axis=2), np.nanmean(np.where(np.isfinite(D), S, np.nan), axis=2), np.nanstd(D, axis=2)


def magnetics(data, lon, lat):
    """EMAG2 anomaly (nT) and its horizontal gradient (nT/km) at each point."""
    with rasterio.open(os.path.join(data, "emag2_sealevel.tif")) as src:
        win = src.window(LON0 - 0.5, LAT0 - 0.5, LON1 + 0.5, LAT1 + 0.5)
        a = src.read(1, window=win).astype(np.float64)
        t = src.window_transform(win)
        a[a <= -99999] = np.nan
        a[a == src.nodata] = np.nan if src.nodata is not None else a[a == src.nodata]
        lat_c = t.f + (np.arange(a.shape[0]) + 0.5) * t.e
        gy, gx = np.gradient(a)
        grad = np.hypot(gx / (t.a * 111.32 * np.cos(np.radians(lat_c))[:, None]), gy / (-t.e * 110.57))
        # Bilinear sample.
        fc = (lon - t.c) / t.a - 0.5
        fr = (lat - t.f) / t.e - 0.5
        def bil(g):
            c0, r0 = np.floor(fc).astype(int), np.floor(fr).astype(int)
            u, v = fc - c0, fr - r0
            at = lambda r, c: g[np.clip(r, 0, g.shape[0] - 1), np.clip(c, 0, g.shape[1] - 1)]
            return (at(r0, c0) * (1 - u) * (1 - v) + at(r0, c0 + 1) * u * (1 - v) + at(r0 + 1, c0) * (1 - u) * v + at(r0 + 1, c0 + 1) * u * v)
        return bil(a), bil(grad)


def geology(data, lon, lat):
    """World geology unit at each point, from Macrostrat (cached in DATA_DIR)."""
    cache = os.path.join(data, "macrostrat_units.json")
    feats = json.load(open(cache)) if os.path.exists(cache) else []
    polys = [shape(f["geometry"]) for f in feats]
    for qy in np.arange(LAT0 + 0.05, LAT1, 0.1):
        for qx in np.arange(LON0 + 0.05, LON1, 0.1):
            p = Point(qx, qy)
            if any(g.covers(p) for g in polys):
                continue
            url = "https://macrostrat.org/api/v2/geologic_units/map?lat=%.4f&lng=%.4f&scale=tiny&format=geojson" % (qy, qx)
            got = json.load(urllib.request.urlopen(url, timeout=60))["success"]["data"]["features"]
            for f in got:
                if f["properties"]["map_id"] not in {g["properties"]["map_id"] for g in feats}:
                    feats.append(f)
                    polys.append(shape(f["geometry"]))
            time.sleep(0.05)
    json.dump(feats, open(cache, "w"))
    tree = STRtree(polys)
    names, granite_pts = [], []
    for x, y in zip(lon, lat):
        p = Point(x, y)
        hit = [i for i in tree.query(p) if polys[i].covers(p)]
        names.append(feats[hit[0]]["properties"]["name"] if hit else "")
    granite = [g for g, f in zip(polys, feats) if re.search(r"granit|intrusive|plutonic", f["properties"]["name"] + " " + str(f["properties"].get("lith", "")), re.I)]
    gt = STRtree(granite)
    dist = []
    for x, y in zip(lon, lat):
        p = Point(x, y)
        g = granite[gt.nearest(p)]
        d = g.distance(p) * 111.0  # degrees to km, close enough at this latitude
        dist.append(d)
    return names, np.array(dist), feats


def main():
    data = sys.argv[1]
    os.makedirs(OUT, exist_ok=True)
    land, elev, slope, relief = terrain(data)
    j, i = np.nonzero(land)
    lon = LON0 + (i + 0.5) * CELL
    lat = LAT1 - (j + 0.5) * CELL
    mag, grad = magnetics(data, lon, lat)
    geol, dgran, feats = geology(data, lon, lat)
    with open(os.path.join(OUT, "peninsula.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["i", "j", "elev_m", "slope_deg", "relief_m", "mag_nt", "mag_grad_nt_km", "granite_km", "geology"])
        for k in range(len(i)):
            w.writerow([i[k], j[k], round(elev[j[k], i[k]]), round(slope[j[k], i[k]], 2), round(relief[j[k], i[k]], 1),
                        round(float(mag[k]), 1), round(float(grad[k]), 3), round(float(dgran[k]), 2), geol[k]])
    sites = gold_sites(data)
    with open(os.path.join(OUT, "peninsula_sites.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["name", "commodity", "lon", "lat", "status", "source"])
        for s in sites:
            w.writerow([s["name"], "gold", round(s["lon"], 5), round(s["lat"], 5), s["status"], s["source"]])
    print("cells", len(i), "of", NX * NY, "sites", len(sites), "geology units", len(feats))
    for s in sites:
        print(" ", s["name"], s["lon"], s["lat"], s["source"])


if __name__ == "__main__":
    main()
