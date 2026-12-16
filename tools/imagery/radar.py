#!/usr/bin/env python3
"""Build the radar fixture for the E31 watch from public data.

    python3 -m venv venv && venv/bin/pip install rasterio
    venv/bin/python tools/imagery/radar.py RAW crates/engines/fixtures/imagery

Sentinel-1 RTC (Copernicus, modified; CC-BY-4.0) comes from the open Planetary
Computer collection `sentinel-1-rtc`. Only the blocks under each 6 km window are
read, VH at 10 m, and kept in RAW so a re-run reads nothing again. CAP_MB stops
a run before the approved download size.

All passes are Sentinel-1A on ascending track 172, January to June, so the two
years differ by the ground and not by the instrument:
- `then`: the last 3 passes of 2018 against the first 12. Little changed in
  those weeks, so a drop here is a false alarm.
- `now`: the last 3 passes of 2026 against all 15 of 2018.

A cell is 24 x 24 pixels (240 m), the same cells as fetch.py. Each number is the
share of its pixels whose median VH, smoothed over 50 m, fell by 3 dB or more.

shortcut: the radar grid is UTM zone 48 at every site, but the Sentinel-2 cells
of three sites are in zone 47. The two are turned by 0.5 degrees, so a corner
cell is up to 25 m off. Warp the radar when a window is wider than 6 km.
"""
import json
import os
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import rasterio

from fetch import SITES, get, window_of

PX, CELL, TRACK, LAST = 600, 24, 172, 3
DROP_DB = -3.0  # half the power; fixed before any result was seen
CAP_MB = int(os.environ.get("CAP_MB", "260"))
API = "https://planetarycomputer.microsoft.com/api"
read_bytes = 0


def passes(lat, lon, year):
    found = get(f"{API}/stac/v1/search", {
        "collections": ["sentinel-1-rtc"], "intersects": {"type": "Point", "coordinates": [lon, lat]},
        "datetime": f"{year}-01-01T00:00:00Z/{year}-06-30T23:59:59Z", "limit": 100})["features"]
    found = [f for f in found if f["properties"]["sat:relative_orbit"] == TRACK
             and f["properties"]["platform"].upper() == "SENTINEL-1A" and "vh" in f["assets"]]
    return sorted(found, key=lambda f: f["properties"]["datetime"])


def read(raw, site, item, token):
    """The window of one pass, from RAW or from the archive."""
    global read_bytes
    path = f"{raw}/{site}_{item['properties']['datetime'][:10]}.npy"
    if os.path.exists(path):
        return np.load(path)
    lat, lon = SITES[site]
    with rasterio.open(f"{item['assets']['vh']['href']}?{token}") as src:
        w = window_of(src, lat, lon, PX)
        if w.col_off < 0 or w.row_off < 0 or w.col_off + PX > src.width or w.row_off + PX > src.height:
            raise RuntimeError(f"{path}: the window leaves the scene")
        bh, bw = src.block_shapes[0]
        for by in range(w.row_off // bh, (w.row_off + PX - 1) // bh + 1):
            for bx in range(w.col_off // bw, (w.col_off + PX - 1) // bw + 1):
                read_bytes += int(src.get_tag_item(f"BLOCK_SIZE_{bx}_{by}", "TIFF", bidx=1) or 1_100_000)
        if read_bytes > CAP_MB * 1e6:
            raise RuntimeError(f"stopped at {read_bytes / 1e6:.0f} MB, over the {CAP_MB} MB cap")
        a = src.read(1, window=w).astype("float32")
        a[(a == src.nodata) | (a <= 0)] = np.nan
        print(path, src.crs, f"[{read_bytes / 1e6:.0f} MB]", flush=True)
    np.save(path, a)
    return a


def smooth(a, n=5):
    """Mean over n x n pixels, gaps left out."""
    pad = np.pad(a, n // 2, mode="edge")
    win = np.lib.stride_tricks.sliding_window_view(pad, (n, n))
    with np.errstate(all="ignore"):
        return np.nanmean(win, axis=(2, 3))


def change_db(before, after):
    med = [smooth(np.nanmedian(np.stack(v), axis=0)) for v in (before, after)]
    return 10 * np.log10(med[1] / med[0])


def main(raw, out):
    token = json.load(urllib.request.urlopen(f"{API}/sas/v1/token/sentinel-1-rtc", timeout=60))["token"]
    rows, dates = ["site,col,row,then,now"], ["site,run,before,after"]
    for site, (lat, lon) in SITES.items():
        old, new = passes(lat, lon, 2018), passes(lat, lon, 2026)[-LAST:]
        with ThreadPoolExecutor(4) as pool:
            img = list(pool.map(lambda i: read(raw, site, i, token), old + new))
        day = [i["properties"]["datetime"][:10] for i in old + new]
        n, db = len(old), []
        for run, b, a in (("then", slice(0, n - LAST), slice(n - LAST, n)), ("now", slice(0, n), slice(n, None))):
            db.append(change_db(img[b], img[a]))
            dates.append(f"{site},{run},{' '.join(day[b])},{' '.join(day[a])}")
        for r in range(PX // CELL):
            for c in range(PX // CELL):
                cut = [d[r * CELL:(r + 1) * CELL, c * CELL:(c + 1) * CELL] for d in db]
                if np.isnan(cut).any():
                    raise RuntimeError(f"{site} {c},{r}: a gap in the radar")
                rows.append(f"{site},{c},{r}," + ",".join(f"{(d <= DROP_DB).mean():.3f}" for d in cut))
    open(f"{out}/radar.csv", "w").write("\n".join(rows) + "\n")
    open(f"{out}/radar_passes.csv", "w").write("\n".join(dates) + "\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
