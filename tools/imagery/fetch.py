#!/usr/bin/env python3
"""Build the E30/E31 imagery fixture from public data.

    python3 -m venv venv && venv/bin/pip install rasterio
    venv/bin/python tools/imagery/fetch.py crates/engines/fixtures/imagery

Each site-year is saved as it arrives (OUT/part) and skipped on a re-run.
YEARS, SCENES and CAP_MB in the environment narrow a run. The committed cells
are `YEARS=2018,2026,2022 SCENES=2 CAP_MB=75`; windows.csv also keeps the
2019-2021 and 2023-2025 rows of an earlier three-scene run. The committed 2026
pictures were read at 40 m, to stay inside the approved download.

Sentinel-2 L2A (Copernicus, modified) comes from the AWS open-data COGs listed
by Earth Search; only the windows below are read, at 20 m. The cross-check is
NASA MODIS MOD13Q1 (250 m, 16-day) from the ORNL DAAC web service.

A site-year is the per-pixel median of the SCENES scenes with the most clear
pixels in the window. Each cell is 12 x 12 pixels (240 m).
"""
import json
import math
import os
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import rasterio
from rasterio.enums import Resampling
from rasterio.warp import transform
from rasterio.windows import Window

# Centres: Raub from crates/app/data/malaysia_sites.csv (USGS 2024); the rest
# are OpenStreetMap place or river points, not surveyed mine outlines.
SITES = {
    "bukit_goh": (3.9150, 103.2550),
    "raub": (3.8243, 101.8556),
    "kechau": (4.3690, 102.0990),
    "sungai_yu": (4.5620, 101.9720),
}
YEARS = [int(y) for y in os.environ.get("YEARS", "2018,2019,2020,2021,2022,2023,2024,2025,2026").split(",")]
PX, CELL = 300, 12  # 300 px x 20 m = 6 km
SCENES = int(os.environ.get("SCENES", "3"))
CAP_MB = int(os.environ.get("CAP_MB", "380"))  # stop before the approved download size
CLEAR = [4, 5, 6, 7]  # SCL: vegetation, bare, water, unclassified

read_bytes = 0
os.environ.setdefault("GDAL_DISABLE_READDIR_ON_OPEN", "EMPTY_DIR")
os.environ.setdefault("GDAL_HTTP_MAX_RETRY", "4")


def get(url, body=None):
    req = urllib.request.Request(url, data=body and json.dumps(body).encode(),
                                 headers={"content-type": "application/json", "accept": "application/json",
                                          "user-agent": "imagery-fixture-script"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=90) as r:
                return json.load(r)
        except Exception:
            if attempt == 3:
                raise
            time.sleep(5 * (attempt + 1))


def window_of(src, lat, lon, px_full):
    xs, ys = transform("EPSG:4326", src.crs, [lon], [lat])
    row, col = src.index(xs[0], ys[0])
    return Window(col - px_full // 2, row - px_full // 2, px_full, px_full)


def read(href, lat, lon, nearest=False):
    """The site window of one band as PX x PX, or None if it leaves the tile."""
    global read_bytes
    with rasterio.open(href) as src:
        res = src.res[0]
        w = window_of(src, lat, lon, round(PX * 20 / res))
        if w.col_off < 0 or w.row_off < 0 or w.col_off + w.width > src.width or w.row_off + w.height > src.height:
            return None
        # Bytes of the compressed blocks GDAL will fetch (overview 0 for 10 m bands).
        ovr, k = (0, 2) if res == 10 else (None, 1)
        bh, bw = src.block_shapes[0]
        for by in range(int(w.row_off / k) // bh, int((w.row_off + w.height - 1) / k) // bh + 1):
            for bx in range(int(w.col_off / k) // bw, int((w.col_off + w.width - 1) / k) // bw + 1):
                kw = dict(bidx=1) if ovr is None else dict(bidx=1, ovr=ovr)
                read_bytes += int(src.get_tag_item(f"BLOCK_SIZE_{bx}_{by}", "TIFF", **kw) or 600_000)
        if read_bytes > CAP_MB * 1e6:
            raise RuntimeError(f"stopped at {read_bytes / 1e6:.0f} MB, over the {CAP_MB} MB cap")
        return src.read(1, window=w, out_shape=(PX, PX),
                        resampling=Resampling.nearest if nearest else Resampling.average)


def scenes(lat, lon, year):
    found = get("https://earth-search.aws.element84.com/v1/search", {
        "collections": ["sentinel-2-l2a"], "intersects": {"type": "Point", "coordinates": [lon, lat]},
        "datetime": f"{year}-01-01T00:00:00Z/{year}-12-31T23:59:59Z",
        "query": {"eo:cloud_cover": {"lt": 60}}, "limit": 200})["features"]
    found.sort(key=lambda f: f["properties"]["eo:cloud_cover"])
    seen, out = set(), []
    for f in found:
        day = f["properties"]["datetime"][:10]
        if day not in seen:
            seen.add(day)
            out.append(f)
    return out[: 2 * SCENES]


def band(item, name, lat, lon):
    a = item["assets"][name]
    dn = read(a["href"], lat, lon)
    if dn is None:
        return None
    # Earth Search has already applied the -1000 offset when this flag is true.
    off = 0.0 if item["properties"].get("earthsearch:boa_offset_applied") else a["raster:bands"][0].get("offset", 0.0)
    r = dn.astype("float32") * 0.0001 + off
    r[dn == 0] = np.nan
    return np.clip(r, 0.0001, None)


def composite(lat, lon, year):
    ranked = []
    for item in scenes(lat, lon, year):
        scl = read(item["assets"]["scl"]["href"], lat, lon, nearest=True)
        if scl is not None:
            ranked.append((np.isin(scl, CLEAR).mean(), item, scl))
    ranked.sort(key=lambda t: -t[0])
    stack, used = {n: [] for n in ("green", "red", "nir", "swir16")}, []
    for _, item, scl in ranked[:SCENES]:
        bands = {n: band(item, n, lat, lon) for n in stack}
        if any(b is None for b in bands.values()):
            continue
        for n, b in bands.items():
            stack[n].append(np.where(np.isin(scl, CLEAR), b, np.nan))
        used.append(item["id"])
    with np.errstate(all="ignore"):
        return {n: np.nanmedian(np.stack(v), axis=0) for n, v in stack.items()}, used


def modis(lat, lon, year):
    """Median NDVI of the good MOD13Q1 pixels in the same 6 km window."""
    base = (f"https://modis.ornl.gov/rst/api/v1/MOD13Q1/subset?latitude={lat}&longitude={lon}"
            "&kmAboveBelow=3&kmLeftRight=3")
    values = []
    for start, end in ((1, 145), (161, 305), (321, 353)):  # 10 composites a request
        got = {}
        for name in ("250m_16_days_NDVI", "250m_16_days_pixel_reliability"):
            try:
                got[name] = get(f"{base}&band={name}&startDate=A{year}{start:03d}&endDate=A{year}{end:03d}")["subset"]
            except urllib.error.HTTPError:  # no composite published yet for these dates
                got[name] = []
        rel = {s["calendar_date"]: s["data"] for s in got["250m_16_days_pixel_reliability"]}
        for s in got["250m_16_days_NDVI"]:
            values += [v * 0.0001 for v, q in zip(s["data"], rel[s["calendar_date"]]) if q in (0, 1) and v > -2000]
    return (float(np.median(values)), len(values)) if values else (math.nan, 0)


def png(path, comp):
    rgb = np.stack([comp["swir16"], comp["nir"], comp["red"]])
    scaled = np.nan_to_num(np.clip(rgb / np.array([0.4, 0.6, 0.3])[:, None, None], 0, 1) * 255).astype("uint8")
    with rasterio.open(path, "w", driver="PNG", width=PX, height=PX, count=3, dtype="uint8") as dst:
        dst.write(scaled)


def site_year(out, site, year):
    lat, lon = SITES[site]
    comp, used = composite(lat, lon, year)
    g, r, n, s = (comp[k] for k in ("green", "red", "nir", "swir16"))
    with np.errstate(all="ignore"):
        ndvi = (n - r) / (n + r)
        wet = (g - s) / (g + s) > 0
    ok = ~np.isnan(ndvi)
    water = ok & wet
    turbid = water & (r > 0.8 * g)
    bare = ok & ~wet & (ndvi < 0.4)
    cells = []
    for row in range(PX // CELL):
        for col in range(PX // CELL):
            sl = (slice(row * CELL, (row + 1) * CELL), slice(col * CELL, (col + 1) * CELL))
            m = ok[sl]
            if m.sum() == 0:
                cells.append(f"{site},{year},{col},{row},0,,,,")
                continue
            cells.append(f"{site},{year},{col},{row},{m.mean():.2f},{ndvi[sl][m].mean():.3f},"
                         f"{bare[sl][m].mean():.2f},{water[sl][m].mean():.2f},{turbid[sl][m].mean():.2f}")
    mv, mn = modis(lat, lon, year)
    window = (f"{site},{year},{lat},{lon},{np.median(ndvi[ok]):.3f},{ok.mean():.2f},"
              f"{mv:.3f},{mn},{' '.join(used)}")
    if year in (min(YEARS), max(YEARS)):
        png(f"{out}/{site}_{year}.png", comp)
    with open(f"{out}/part/{site}_{year}.csv", "w") as f:
        f.write("\n".join([window, *cells]) + "\n")
    print(window, f"[{read_bytes / 1e6:.0f} MB]", flush=True)


def main(out):
    os.makedirs(f"{out}/part", exist_ok=True)
    wanted = [(site, year) for year in YEARS for site in SITES]
    # The servers are slow and the work is mostly waiting, so run site-years side by side.
    with ThreadPoolExecutor(4) as pool:
        jobs = {pool.submit(site_year, out, s, y): (s, y)
                for s, y in wanted if not os.path.exists(f"{out}/part/{s}_{y}.csv")}
        for job, key in jobs.items():
            if job.exception():
                print(*key, job.exception(), flush=True)
    cells = ["site,year,col,row,clear,ndvi,bare,water,turbid"]
    windows = ["site,year,lat,lon,s2_ndvi,s2_clear,modis_ndvi,modis_pixels,scenes"]
    for name in sorted(os.listdir(f"{out}/part")):
        window, *rows = open(f"{out}/part/{name}").read().splitlines()
        windows.append(window)
        cells += rows
    open(f"{out}/cells.csv", "w").write("\n".join(cells) + "\n")
    open(f"{out}/windows.csv", "w").write("\n".join(windows) + "\n")


if __name__ == "__main__":
    main(sys.argv[1])
