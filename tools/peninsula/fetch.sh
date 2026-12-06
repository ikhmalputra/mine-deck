#!/usr/bin/env bash
# Download the public data tools/peninsula/build.py reads into DATA_DIR.
# Hosts: www.sciencebase.gov, mrdata.usgs.gov, www.ngdc.noaa.gov,
# copernicus-dem-90m.s3.amazonaws.com (and macrostrat.org, read by build.py).
set -euo pipefail
D=${1:?usage: fetch.sh DATA_DIR}
mkdir -p "$D/dem" "$D/indopac"
# USGS Indo-Pacific mineral industries GIS (2024), doi:10.5066/P13YRCDU
curl -sL -o "$D/indopac.gdb.zip" "https://www.sciencebase.gov/catalog/file/get/65caa1aed34ef4b119cb3427?f=__disk__7e%2F39%2Fc4%2F7e39c456982e2fd5f0d58e3b806e2fcde3b0cc1b"
(cd "$D/indopac" && unzip -qo ../indopac.gdb.zip)
# USGS MRDS records in the region
curl -s -o "$D/mrds.gml" "https://mrdata.usgs.gov/services/wfs/mrds?request=GetFeature&service=WFS&version=1.0.0&typeName=mrds&bbox=99.5,1.2,104.6,6.8"
# EMAG2v3 sea-level magnetic anomaly (about 230 MB)
curl -s -o "$D/emag2_sealevel.tif" "https://www.ngdc.noaa.gov/geomag/data/EMAG2/EMAG2_V3_20170530/EMAG2_V3_20170530_Sealevel.tif"
# Copernicus DEM GLO-90 tiles (tiles over open sea do not exist)
for la in 01 02 03 04 05 06; do for lo in 100 101 102 103 104; do
  n=Copernicus_DSM_COG_30_N${la}_00_E${lo}_00_DEM
  curl -s -f -o "$D/dem/$n.tif" "https://copernicus-dem-90m.s3.amazonaws.com/$n/$n.tif" || rm -f "$D/dem/$n.tif"
done; done
