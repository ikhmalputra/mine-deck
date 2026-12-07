#!/usr/bin/env python3
"""State borders for the Discovery map, from Natural Earth 1:10m admin-1.

Usage: states.py NE_DIR   (the unzipped ne_10m_admin_1_states_provinces)
Writes crates/app/data/malaysia_states.json. Standard library only.
"""
import json
import os
import struct
import sys

OUT = os.path.join("crates", "app", "data", "malaysia_states.json")
NAME = "ne_10m_admin_1_states_provinces"
BOX = (97.0, -1.5, 121.5, 9.5)  # west, south, east, north: what the map can show
# Neighbouring land, drawn for orientation: name, and where to write it.
NEAR = {
    "THA": [("Thailand", 100.3, 7.9)],
    "IDN": [("Indonesia", 100.6, 1.1), ("Indonesia", 113.6, 0.5)],
    "BRN": [("Brunei", 114.7, 4.5)],
    "SGP": [("Singapore", 103.85, 1.25)],
    "PHL": [("Philippines", 120.4, 6.4)],
}


def table(path):
    with open(path, "rb") as f:
        b = f.read()
    count, head, size = struct.unpack("<IHH", b[4:12])
    fields, at = [], 32
    while b[at] != 0x0D:
        fields.append((b[at:at + 11].split(b"\0")[0].decode(), b[at + 16]))
        at += 32
    for r in range(count):
        at, row = head + r * size + 1, {}
        for name, length in fields:
            row[name.lower()] = b[at:at + length].decode("utf-8", "replace").strip(" \0")
            at += length
        yield row


def shapes(path):
    with open(path, "rb") as f:
        b = f.read()
    at = 100
    while at < len(b):
        length = struct.unpack(">i", b[at + 4:at + 8])[0] * 2
        c = b[at + 8:at + 8 + length]
        at += 8 + length
        if struct.unpack("<i", c[:4])[0] != 5:  # polygons only
            yield []
            continue
        parts, points = struct.unpack("<ii", c[36:44])
        starts = list(struct.unpack(f"<{parts}i", c[44:44 + 4 * parts])) + [points]
        xy = struct.unpack(f"<{2 * points}d", c[44 + 4 * parts:44 + 4 * parts + 16 * points])
        pts = list(zip(xy[0::2], xy[1::2]))
        yield [pts[a:z] for a, z in zip(starts, starts[1:])]


def simplify(pts, tol):
    """Douglas-Peucker."""
    keep = {0, len(pts) - 1}
    todo = [(0, len(pts) - 1)]
    while todo:
        a, z = todo.pop()
        (ax, ay), (zx, zy) = pts[a], pts[z]
        dx, dy = zx - ax, zy - ay
        n = (dx * dx + dy * dy) ** 0.5
        far, at = tol, None
        for k in range(a + 1, z):
            px, py = pts[k]
            d = abs(dx * (py - ay) - dy * (px - ax)) / n if n else ((px - ax) ** 2 + (py - ay) ** 2) ** 0.5
            if d > far:
                far, at = d, k
        if at is not None:
            keep.add(at)
            todo += [(a, at), (at, z)]
    return [pts[k] for k in sorted(keep)]


def box(r):
    xs, ys = [p[0] for p in r], [p[1] for p in r]
    return min(xs), min(ys), max(xs), max(ys)


def area(r):
    w, s, e, n = box(r)
    return (e - w) * (n - s)


def rings(parts, tol, least):
    """The parts the map can show, thinned; the largest part always stays."""
    seen = [r for r in parts if not (box(r)[2] < BOX[0] or box(r)[0] > BOX[2] or box(r)[3] < BOX[1] or box(r)[1] > BOX[3])]
    big = max(seen, key=area, default=None)
    out = []
    for r in seen:
        if r is not big and area(r) < least:
            continue
        s = simplify(r, tol)
        if len(s) >= 4:
            out.append([[round(x, 3), round(y, 3)] for x, y in s])
    return out


def main(folder):
    base = os.path.join(folder, NAME)
    states, near = [], {}
    for row, parts in zip(table(base + ".dbf"), shapes(base + ".shp")):
        code = row["adm0_a3"]
        if code == "MYS":
            states.append({"name": row["name"], "lon": round(float(row["longitude"]), 3),
                           "lat": round(float(row["latitude"]), 3), "rings": rings(parts, 0.006, 0.0004)})
        elif code in NEAR and parts:
            near.setdefault(code, []).extend(rings(parts, 0.025, 0.01))
    states.sort(key=lambda s: s["name"])
    out = {
        "source": "Natural Earth 1:10m admin-1 states and provinces, public domain",
        "states": states,
        "neighbours": [{"rings": near[c], "labels": [{"name": n, "lon": x, "lat": y} for n, x, y in NEAR[c]]}
                       for c in NEAR if near.get(c)],
    }
    with open(OUT, "w") as f:
        json.dump(out, f, separators=(",", ":"), ensure_ascii=False)
        f.write("\n")
    print(f"{OUT}: {len(states)} states: " + ", ".join(s["name"] for s in states))


if __name__ == "__main__":
    main(sys.argv[1])
