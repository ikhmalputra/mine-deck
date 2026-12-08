#!/usr/bin/env python3
"""Cut the ground around the Selinsing drill holes from Copernicus DEM GLO-90.

    python tools/selinsing/terrain.py DEM_TILE.tif

DEM_TILE is Copernicus_DSM_COG_30_N04_00_E101_00_DEM.tif, which
tools/peninsula/fetch.sh downloads. Needs rasterio and pyproj.

Writes crates/app/data/selinsing_ground.json: heights in metres on a square
grid in the company's map grid (MRSO, EPSG:3168), west to east then south to
north. Prints how the heights compare with the surveyed hole collars.
"""
import csv
import json
import statistics
import sys

import rasterio
from pyproj import Transformer

# The holes and the Selinsing mine point, with room around them.
EAST0, NORTH0, STEP, NX, NY = 420_000, 469_600, 50, 51, 69

to_wgs84 = Transformer.from_crs(3168, 4326, always_xy=True)
dem = rasterio.open(sys.argv[1])
band = dem.read(1)


def height(east, north):
    lon, lat = to_wgs84.transform(east, north)
    # Bilinear between the four nearest pixel centres.
    col, row = ~dem.transform * (lon, lat)
    col, row = col - 0.5, row - 0.5
    c, r = int(col), int(row)
    a, b = col - c, row - r
    top = band[r, c] * (1 - a) + band[r, c + 1] * a
    low = band[r + 1, c] * (1 - a) + band[r + 1, c + 1] * a
    return float(top * (1 - b) + low * b)


z = [round(height(EAST0 + i * STEP, NORTH0 + j * STEP), 1) for j in range(NY) for i in range(NX)]
with open("crates/app/data/selinsing_ground.json", "w") as f:
    json.dump({"east0": EAST0, "north0": NORTH0, "step": STEP, "nx": NX, "ny": NY, "z": z}, f, separators=(",", ":"))

lon, lat = to_wgs84.transform(421_500, 470_500)
print(f"mine point {lat:.4f} N {lon:.4f} E; ground {min(z):.0f} to {max(z):.0f} m")
holes = list(csv.DictReader(open("crates/app/data/selinsing_holes.csv")))
good = [h for h in holes if not 618 <= int("".join(filter(str.isdigit, h["hole"])) or 0) <= 631]
diff = [height(float(h["east"]), float(h["north"])) - float(h["rl"]) for h in good]
print(f"ground minus surveyed collar, {len(diff)} holes: median {statistics.median(diff):.1f} m, "
      f"middle half {statistics.quantiles(diff, n=4)[0]:.1f} to {statistics.quantiles(diff, n=4)[2]:.1f} m")
for rl_min in (95,):
    d = [height(float(h["east"]), float(h["north"])) - float(h["rl"]) for h in good if float(h["rl"]) >= rl_min]
    print(f"holes starting at {rl_min} m or higher ({len(d)}): median {statistics.median(d):.1f} m")
