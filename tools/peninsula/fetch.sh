#!/usr/bin/env bash
# Download the public data tools/peninsula/build.py reads into DATA_DIR.
# Hosts: www.sciencebase.gov, mrdata.usgs.gov, naciscdn.org,
# copernicus-dem-90m.s3.amazonaws.com (and macrostrat.org and www.ngdc.noaa.gov,
# read by build.py).
set -euo pipefail
D=${1:?usage: fetch.sh DATA_DIR}
mkdir -p "$D/dem" "$D/indopac" "$D/ne"
# USGS Indo-Pacific mineral industries GIS (2024), doi:10.5066/P13YRCDU.
# ScienceBase may answer scripts with a browser check: if the zip is not a zip,
# download it in a browser from https://doi.org/10.5066/P13YRCDU into $D.
curl -fsSL -o "$D/indopac.gdb.zip" "https://www.sciencebase.gov/catalog/file/get/65caa1aed34ef4b119cb3427?f=__disk__7e%2F39%2Fc4%2F7e39c456982e2fd5f0d58e3b806e2fcde3b0cc1b"
(cd "$D/indopac" && unzip -qo ../indopac.gdb.zip)
# USGS MRDS records in the region
curl -fsS -o "$D/mrds.gml" "https://mrdata.usgs.gov/services/wfs/mrds?request=GetFeature&service=WFS&version=1.0.0&typeName=mrds&bbox=99.5,0.5,119.5,7.6"
# Natural Earth 1:10m countries (public domain), for the Malaysia outline
curl -fsSL -o "$D/ne/admin0.zip" "https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_0_countries.zip"
(cd "$D/ne" && unzip -qo admin0.zip)
# Natural Earth 1:10m states (public domain): then run tools/peninsula/states.py "$D/ne"
curl -fsSL -o "$D/ne/admin1.zip" "https://naciscdn.org/naturalearth/10m/cultural/ne_10m_admin_1_states_provinces.zip"
(cd "$D/ne" && unzip -qo admin1.zip)
# Copernicus DEM GLO-90 tiles: the peninsula, then Sabah and Sarawak (tiles over open sea do not exist)
tiles() {
  for la in 01 02 03 04 05 06; do for lo in 099 100 101 102 103 104; do echo "N${la}_00_E${lo}_00"; done; done
  for la in 00 01 02 03 04 05 06 07; do for lo in $(seq 109 119); do echo "N${la}_00_E$(printf %03d "$lo")_00"; done; done
}
for t in $(tiles); do
  n=Copernicus_DSM_COG_30_${t}_DEM
  # A tile over open sea does not exist (HTTP error, exit 22). Any other
  # failure stops the run: a missing land tile would read as sea.
  [ -s "$D/dem/$n.tif" ] || curl -fsS -o "$D/dem/$n.tif" "https://copernicus-dem-90m.s3.amazonaws.com/$n/$n.tif" || {
    rc=$?; rm -f "$D/dem/$n.tif"; [ "$rc" = 22 ] || { echo "tile $t failed (curl $rc)" >&2; exit "$rc"; }; }
done
