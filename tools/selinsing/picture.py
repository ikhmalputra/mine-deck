#!/usr/bin/env python3
"""Cut the satellite picture of the Selinsing ground from one Sentinel-2 scene.

    python tools/selinsing/picture.py

Reads only the mine area (about 2 MB) of the true-colour file of 7 April 2026
from the open copy on AWS. Needs rasterio.

Writes crates/app/data/selinsing_picture.png: one pixel for each 10 m of the
ground that terrain.py cuts, in the same map grid (MRSO, EPSG:3168), north up.
"""
import numpy as np
import rasterio
from rasterio.transform import from_origin
from rasterio.warp import Resampling, reproject

SCENE = ("https://sentinel-cogs.s3.us-west-2.amazonaws.com/sentinel-s2-l2a-cogs/"
         "47/N/RE/2026/4/S2C_47NRE_20260407_0_L2A/TCI.tif")
# terrain.py's cut: 420000 to 422500 east, 469600 to 473000 north.
WEST, NORTH, PIXEL, WIDTH, HEIGHT = 420_000, 473_000, 10, 250, 340

rgb = np.zeros((3, HEIGHT, WIDTH), np.uint8)
with rasterio.Env(GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR"), rasterio.open(SCENE) as scene:
    for band in range(3):
        reproject(rasterio.band(scene, band + 1), rgb[band], dst_crs="EPSG:3168",
                  dst_transform=from_origin(WEST, NORTH, PIXEL, PIXEL), resampling=Resampling.bilinear)
with rasterio.open("crates/app/data/selinsing_picture.png", "w", driver="PNG",
                   width=WIDTH, height=HEIGHT, count=3, dtype="uint8") as out:
    out.write(rgb)
