#!/usr/bin/env python3
"""Build the Malaysia evidence grid (the peninsula, Sabah and Sarawak) from public data.

Every layer is real and public. Nothing is invented:

- Known gold sites: USGS "Compilation of Geospatial Data (GIS) for the Mineral
  Industries of Select Countries in the Indo-Pacific" (2024, doi:10.5066/P13YRCDU)
  and the USGS Mineral Resources Data System (MRDS). Public domain.
- Terrain: Copernicus DEM GLO-90 (ESA, free licence with attribution), read
  from the public AWS bucket copernicus-dem-90m.
- Magnetics: EMAG2v3 sea-level magnetic anomaly grid (NOAA NCEI, public domain).
- Geology: Generalized Geology of the World (Chorlton 2007, GSC Open File 5529)
  through the Macrostrat API (CC-BY 4.0).
- Malaysian ground: Natural Earth 1:10m admin-0 countries (public domain).

Output: crates/app/data/malaysia.csv (one row per land cell) and
crates/app/data/malaysia_sites.csv (the labelled sites), plus SOURCES.md.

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
import shapely
import rasterio
from rasterio.transform import rowcol
from shapely.geometry import Point, shape
from shapely.strtree import STRtree

# Region: Peninsular Malaysia, Sabah and Sarawak in one grid (the sea between
# holds no cells). crates/app/src/peninsula.rs uses the same edges.
LON0, LON1, LAT0, LAT1 = 99.6, 119.4, 0.8, 7.5
CELL = 0.025  # degrees (about 2.8 km)
NX, NY = round((LON1 - LON0) / CELL), round((LAT1 - LAT0) / CELL)
OUT = os.path.join("crates", "app", "data")

# Malaysian ground only: the site lists cover Malaysia, so Sumatra, southern
# Thailand, Brunei and Kalimantan are left out rather than counted as barren.
MALAYSIA = None


def load_malaysia(data):
    global MALAYSIA
    shp = os.path.join(data, "ne", "ne_10m_admin_0_countries.shp")
    df = pyogrio.read_dataframe(shp, columns=["ADM0_A3"])
    MALAYSIA = df[df["ADM0_A3"] == "MYS"].geometry.union_all()
    shapely.prepare(MALAYSIA)


def malaysia(x, y):
    return bool(shapely.contains_xy(MALAYSIA, x, y))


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
            source="Monument Mining, Selinsing NI 43-101 (2019): 421500E 470500N, 4°15'N 101°47'10\"E"),
       # A copper-gold porphyry (39 t gold, 1975-1999). MRDS lists copper first, so
       # the gold filter skips it; its other MRDS record (10081088) sits 150 km away.
       dict(name="Mamut", lon=116.64942, lat=6.0177, status="Closed (1999)",
            source="USGS MRDS 10134016 (plant), see research_notes/Southeast Asia open prospectivity data/sabah_sarawak.md")]
# Bau, Sarawak: no public database places its gold. Read by eye from the gridded maps of
# the company study; see the same research note. Test sites only.
ADD += [dict(name=n, lon=x, lat=y, status=s,
             source="Besra, Bau Project Feasibility Study (2013), Figure " + f
             + ", read from the map grid (UTM 49N, within a few hundred metres)")
        for n, x, y, s, f in [("Jugan (Bau)", 110.2035, 1.4495, "Exploration", "24-2"),
                              ("Tai Parit (Bau)", 110.1509, 1.413, "Closed (1997)", "7-2"),
                              ("Pejiru (Bau)", 110.0931, 1.366, "Exploration", "7-10")]]
# Mantri, Sabah: gold in veins in young volcanic rock. The hill's position, not an outcrop's.
ADD += [dict(name="Bukit Mantri", lon=118.084, lat=4.506, status="Mining lease (2013)",
             source="JICA report 10986800 part 2 (1991 survey): 1.16 to 3.42 g/t gold in 6 of 19 vein samples. The hill, read from Figure II-2-8, within about 3 km")]
MERGE_KM = 6  # one label per centre; crates/app/src/peninsula.rs MERGE_KM matches
# EMAG2v3 is tiled, so a window read fetches about 1 MB instead of the 240 MB file.
EMAG2 = "/vsicurl/https://www.ngdc.noaa.gov/geomag/data/EMAG2/EMAG2_V3_20170530/EMAG2_V3_20170530_Sealevel.tif"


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
        if any(same_site(get("site_name"), t["name"]) for t in sites):
            print("  MRDS", get("site_name"), "is already held")
            continue
        lon, lat = map(float, re.search(r"<gml:Point.*?<gml:coordinates>(.*?)</gml:coordinates>", f, re.S).group(1).split(","))
        if LON0 <= lon <= LON1 and LAT0 <= lat <= LAT1:
            sites.append(dict(name=get("site_name"), lon=lon, lat=lat, status=get("dev_stat"), source="USGS MRDS " + get("dep_id")))
    return curate(sites)


# Words that start many names; matching on one would merge unrelated sites.
GENERIC = {"bukit", "sungai", "gunung", "kampung", "kuala", "mine", "gold", "ulu", "batu"}


def same_site(mrds, name):
    """True when an MRDS record names a site the 2024 compilation holds: its
    first distinctive word appears in the compilation's name."""
    words = [w for w in mrds.lower().split() if w not in GENERIC]
    return bool(words) and words[0] in name.lower().split()


assert same_site("Penjom", "Penjom Gold Mine")
assert not same_site("Bukit Ibam", "Bukit Koman")
assert not same_site("Mine", "Rompin gold mine")


def curate(sites):
    """Apply DROP, RENAME and ADD, then keep one site per centre: merge records
    within MERGE_KM, keeping the first (stated locations, then the 2024
    compilation, then MRDS)."""
    for s in sites:
        s["name"] = RENAME.get(s["name"].strip(), s["name"].strip())
    # Precise USGS locations (flag E) before rough ones (flag A, about 1 km), so
    # that a merge keeps, for example, the Penjom mine over a point 3.5 km away.
    sites = ADD + sorted((s for s in sites if s["name"] not in DROP), key=lambda s: "location E" not in s["source"])
    # USGS names an unnamed mine "Mine in <town>"; a client reads that as a placeholder.
    for s in sites:
        s["name"] = re.sub(r"^Mine in (.+)$", r"\1 gold mine", s["name"])
    kept = []
    for s in sites:
        if malaysia(s["lon"], s["lat"]) and all(km(s, k) > MERGE_KM for k in kept):
            kept.append(s)
    return kept


def km(a, b):
    dx = (a["lon"] - b["lon"]) * 111.32 * math.cos(math.radians((a["lat"] + b["lat"]) / 2))
    return math.hypot(dx, (a["lat"] - b["lat"]) * 110.57)


def ns_grain(jx, jy):
    """North-south grain per cell, from the summed squares of the east-west (jx) and
    north-south (jy) slopes over the 3 x 3 cells around it: +1 when ridges and
    valleys run north-south, -1 when they run east-west, 0 on flat ground."""
    def box(a):
        p = np.pad(a, 1)
        return sum(p[r:r + a.shape[0], c:c + a.shape[1]] for r in range(3) for c in range(3))
    x, y = box(jx), box(jy)
    return np.divide(x - y, x + y, out=np.zeros_like(x), where=x + y > 0)


def terrain(data):
    """Mean elevation, mean slope, relief (std of elevation) and north-south
    grain per cell, and which cells are Malaysian land. Read tile by tile: the region is too large
    to hold at 90 m in memory."""
    elev, slope, relief = (np.full((NY, NX), np.nan) for _ in range(3))
    land = np.zeros((NY, NX), bool)
    jx, jy = np.zeros((NY, NX)), np.zeros((NY, NX))
    for name in sorted(os.listdir(os.path.join(data, "dem"))):
        m = re.search(r"_N(\d\d)_00_E(\d\d\d)_00_DEM\.tif$", name)
        if not m:
            continue
        with rasterio.open(os.path.join(data, "dem", name)) as src:
            dem = src.read(1).astype(np.float64)
            res = src.transform.a
        north, west = int(m.group(1)) + 1, int(m.group(2))
        lat_c = north - (np.arange(dem.shape[0]) + 0.5) * res
        gy, gx = np.gradient(dem)
        east, north_ = gx / (res * 111320 * np.cos(np.radians(lat_c))[:, None]), gy / (res * 110570)
        s = np.degrees(np.arctan(np.hypot(east, north_)))
        k = round(CELL / res)
        ny, nx = dem.shape[0] // k, dem.shape[1] // k
        blk = lambda a: a[:ny * k, :nx * k].reshape(ny, k, nx, k).transpose(0, 2, 1, 3).reshape(ny, nx, k * k)
        D, S = blk(dem), blk(s)
        E, N = blk(east ** 2).sum(axis=2), blk(north_ ** 2).sum(axis=2)
        j0, i0 = round((LAT1 - north) / CELL), round((west - LON0) / CELL)
        for jj in range(ny):
            for ii in range(nx):
                J, I = j0 + jj, i0 + ii
                if 0 <= J < NY and 0 <= I < NX:
                    elev[J, I], slope[J, I], relief[J, I] = D[jj, ii].mean(), S[jj, ii].mean(), D[jj, ii].std()
                    jx[J, I], jy[J, I] = E[jj, ii], N[jj, ii]
                    land[J, I] = np.mean(D[jj, ii] > 0) > 0.5 and malaysia(LON0 + (I + 0.5) * CELL, LAT1 - (J + 0.5) * CELL)
    return land, elev, slope, relief, ns_grain(jx, jy)


def magnetics(data, lon, lat):
    """EMAG2 anomaly (nT) and its horizontal gradient (nT/km) at each point."""
    with rasterio.open(EMAG2) as src:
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
            if MALAYSIA.distance(p) > 0.15 or any(g.covers(p) for g in polys):
                continue
            url = "https://macrostrat.org/api/v2/geologic_units/map?lat=%.4f&lng=%.4f&scale=tiny&format=geojson" % (qy, qx)
            for attempt in range(4):
                try:
                    got = json.load(urllib.request.urlopen(url, timeout=60))["success"]["data"]["features"]
                    break
                except OSError:
                    if attempt == 3:
                        raise
                    time.sleep(5 * (attempt + 1))
            new = [f for f in got if f["properties"]["map_id"] not in {g["properties"]["map_id"] for g in feats}]
            for f in new:
                feats.append(f)
                polys.append(shape(f["geometry"]))
            if new:  # keep what was fetched, so a rerun resumes after a failure
                json.dump(feats, open(cache, "w"))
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


def write_cells(data):
    land, elev, slope, relief, grain = terrain(data)
    j, i = np.nonzero(land)
    lon = LON0 + (i + 0.5) * CELL
    lat = LAT1 - (j + 0.5) * CELL
    mag, grad = magnetics(data, lon, lat)
    geol, dgran, feats = geology(data, lon, lat)
    with open(os.path.join(OUT, "malaysia.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["i", "j", "elev_m", "slope_deg", "relief_m", "mag_nt", "mag_grad_nt_km", "granite_km", "geology", "ns_grain"])
        for k in range(len(i)):
            w.writerow([i[k], j[k], round(elev[j[k], i[k]]), round(slope[j[k], i[k]], 2), round(relief[j[k], i[k]], 1),
                        round(float(mag[k]), 1), round(float(grad[k]), 3), round(float(dgran[k]), 2), geol[k],
                        round(float(grain[j[k], i[k]]), 3)])
    print("cells", len(i), "of", NX * NY, "geology units", len(feats))


def write_sites(sites):
    # A failed download yields no sites; never write a model with none.
    assert len(sites) >= 10, "only %d gold sites: check the downloads" % len(sites)
    with open(os.path.join(OUT, "malaysia_sites.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["name", "commodity", "lon", "lat", "status", "source"])
        for s in sites:
            w.writerow([s["name"], "gold", round(s["lon"], 5), round(s["lat"], 5), s["status"], s["source"]])
    print("sites", len(sites))
    for s in sites:
        print(" ", s["name"], s["lon"], s["lat"], s["source"])


def main():
    data = sys.argv[1]
    os.makedirs(OUT, exist_ok=True)
    load_malaysia(data)
    write_cells(data)
    write_sites(gold_sites(data))


if __name__ == "__main__":
    main()
