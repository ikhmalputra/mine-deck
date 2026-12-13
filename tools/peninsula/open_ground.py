#!/usr/bin/env python3
"""E35 open ground: the share of each model cell inside a mapped reserve.

Usage: open_ground.py OSM_PBF DOSM_CSV
  OSM_PBF   malaysia-singapore-brunei-latest.osm.pbf from download.geofabrik.de
  DOSM_CSV  forest_reserve_state.csv from storage.data.gov.my (CC BY 4.0)
Needs the Python packages osmium and shapely.

Writes, from the repository root:
  crates/app/data/open_ground.csv         i, j, share, kind, name: cells with any mapped reserve
  crates/app/data/open_ground_states.csv  state, mapped and gazetted forest reserve km² (DOSM gives ha)
open_ground.csv is made from OpenStreetMap, so it is under the ODbL.
"""
import csv
import json
import math
import os
import re
import sys

import osmium
import shapely
from shapely import wkb

DATA = os.path.join("crates", "app", "data")
LON0, LAT1, CELL = 99.6, 7.5, 0.025  # the model grid, as in build.py and peninsula.rs
KM_LAT = 110.57

# A forest reserve by name or tag; it is what DOSM's gazetted area counts.
RESERVE = re.compile(r"hutan simpan|forest reserve|\bH\.?S\.?K?\b", re.I)
# Other protected ground by name; national and state parks are not forest reserves.
PROTECTED = re.compile(r"taman negara|national park|state park|taman negeri|wildlife|hidupan liar|marine park|"
                       r"bird sanctuary|rimba|sanctuary|conservation area|nature reserve", re.I)


def kind(tags):
    """'reserve', 'protected' or None, for one OSM area."""
    name = " ".join(tags.get(k, "") for k in ("name", "name:en", "name:ms", "alt_name", "official_name"))
    if tags.get("boundary") == "forest" or RESERVE.search(name):
        return "reserve"
    if tags.get("boundary") in ("protected_area", "national_park") or tags.get("leisure") == "nature_reserve":
        return "protected"
    if tags.get("landuse") == "forest" and PROTECTED.search(name):
        return "protected"
    return None


def areas(pbf):
    """(kind, name, polygon) for each reserve or protected area in the file."""
    out, f = [], osmium.geom.WKBFactory()
    want = osmium.filter.TagFilter(("boundary", "protected_area"), ("boundary", "national_park"),
                                   ("boundary", "forest"), ("leisure", "nature_reserve"), ("landuse", "forest"))
    for o in osmium.FileProcessor(pbf).with_areas(want).with_filter(osmium.filter.EntityFilter(osmium.osm.AREA)):
        tags = dict(o.tags)
        k = kind(tags)
        if not k:
            continue
        try:
            g = shapely.make_valid(wkb.loads(f.create_multipolygon(o), hex=True))
        except Exception as e:  # a broken ring in OSM: skip it, and say so
            print("  skipped", tags.get("name", o.orig_id()), e)
            continue
        if not g.is_empty:
            out.append((k, tags.get("name", ""), g))
    return out


def km2(g):
    """Area in km², close enough at Malaysia's latitudes for a share."""
    return 0.0 if g.is_empty else g.area * KM_LAT * KM_LAT * math.cos(math.radians(g.centroid.y))


def main(pbf, dosm):
    found = areas(pbf)
    print("areas", len(found), "reserves", sum(k == "reserve" for k, _, _ in found))
    assert len(found) > 100, "too few areas: check the download"
    geoms = [g for _, _, g in found]
    tree = shapely.STRtree(geoms)
    cells = []
    with open(os.path.join(DATA, "malaysia.csv")) as f:
        for r in csv.DictReader(f):
            cells.append((int(r["i"]), int(r["j"])))
    rows = []
    for i, j in cells:
        x0, y1 = LON0 + i * CELL, LAT1 - j * CELL
        box = shapely.box(x0, y1 - CELL, x0 + CELL, y1)
        hits = tree.query(box, predicate="intersects")
        if len(hits) == 0:
            continue
        cover = shapely.union_all([geoms[h] for h in hits]).intersection(box)
        share = cover.area / box.area
        if share < 0.01:
            continue
        # The kind and name of the area that covers most of the cell.
        big = max(hits, key=lambda h: geoms[h].intersection(box).area)
        rows.append((i, j, round(min(share, 1.0), 3), found[big][0], found[big][1]))
    with open(os.path.join(DATA, "open_ground.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["i", "j", "share", "kind", "name"])
        w.writerows(rows)
    print("cells with a mapped reserve", len(rows), "of", len(cells))

    # Mapped forest reserve area per state, against the gazetted area.
    states = json.load(open(os.path.join(DATA, "malaysia_states.json")))["states"]
    reserves = shapely.union_all([g for k, _, g in found if k == "reserve"])
    gazetted = {}
    with open(dosm) as f:
        for r in csv.DictReader(f):
            gazetted.setdefault(r["state"], []).append(r)
    with open(os.path.join(DATA, "open_ground_states.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["state", "mapped_km2", "gazetted_km2", "year"])
        for s in states:
            poly = shapely.make_valid(shapely.MultiPolygon([shapely.Polygon(r) for r in s["rings"]]))
            mapped = km2(reserves.intersection(poly))
            g = max(gazetted.get(s["name"], []), key=lambda r: r["date"], default=None)
            # DOSM gives hectares.
            w.writerow([s["name"], round(mapped), round(float(g["area"]) / 100) if g else "", g["date"][:4] if g else ""])
            print(" ", s["name"], round(mapped), g and g["area"])


if __name__ == "__main__":
    main(*sys.argv[1:3])
