#!/usr/bin/env bash
# Source archive for the optional R zonal comparison. Use a disposable user environment.
set -euo pipefail
work=$(realpath "${1:?pass the work directory}")
r="$work/zonal-env"
pkg="$work/zonal.tar.gz"
if [[ ! -s "$pkg" ]]; then
    curl -fsSL "https://codeload.github.com/mikejohnson51/zonal/tar.gz/8d932f3d419489f90e7ab6c6afa085791324dc46" -o "$pkg"
fi
echo "d64db5548a9130d59c4dd53a13744c3ee7f9b78d000b066e0cb7c92c0124a7d0  $pkg" | sha256sum -c -
export R_LIBS_USER="$work/zonal-lib" PROJ_DATA="$r/share/proj" GDAL_DATA="$r/share/gdal"
export LD_LIBRARY_PATH="$r/lib/R/lib:$r/lib"
mkdir -p "$R_LIBS_USER"
"$r/bin/R" CMD INSTALL --no-multiarch -l "$R_LIBS_USER" "$pkg"
"$r/bin/Rscript" --vanilla -e 'stopifnot(as.character(packageVersion("zonal")) == "0.1.1")'
