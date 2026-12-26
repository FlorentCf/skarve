#!/usr/bin/env bash
# Run a command against an isolated, temporary-by-convention comparison cluster.
# The files remain in JOB for inspection. Supply a fresh path for each run.
set -euo pipefail
if [[ $# -lt 3 || $EUID -eq 0 ]]; then
    echo "Usage (unprivileged user): bash postgres.sh POSTGIS_PREFIX JOB COMMAND [ARGS...]" >&2
    exit 2
fi
prefix=$(realpath "$1")
mkdir -m 700 -- "$2"
job=$(realpath "$2")
shift 2
socket="$job/socket"
data="$job/db"
mkdir -m 700 "$socket"
cpu=$(python -c 'import os;print(min(os.sched_getaffinity(0)))')
function skarve_benchmark_cluster_command() {
    local tool=$1
    shift
    env -i PATH="$prefix/bin:/usr/bin:/bin" LD_LIBRARY_PATH="$prefix/lib" LANG=C \
        GDAL_DATA="$prefix/share/gdal" PROJ_DATA="$prefix/share/proj" PROJ_NETWORK=OFF \
        PGDATABASE=postgres PGHOST="$socket" PGPORT=55428 OMP_NUM_THREADS=1 \
        taskset -c "$cpu" "$prefix/bin/$tool" "$@"
}
# The pg_ctl server option string is parsed by a shell.
if [[ ! "$job" =~ ^/[a-zA-Z0-9._/-]+$ ]]; then
    echo "Use a simple job path" >&2
    exit 2
fi
skarve_benchmark_cluster_command initdb -D "$data" --locale=C --encoding=UTF8 --auth-local=peer --auth-host=reject \
    > "$job/init.log"
opts="-h '' -k $socket -p 55428 -c unix_socket_permissions=0700 -c jit=off"
opts+=" -c max_parallel_workers_per_gather=0 -c shared_buffers=256MB"
skarve_benchmark_cluster_command pg_ctl -D "$data" -o "$opts" -l "$job/server.log" -w start
trap 'skarve_benchmark_cluster_command pg_ctl -D "$data" -w stop -m fast' EXIT
skarve_benchmark_cluster_command psql -X -v ON_ERROR_STOP=1 \
    -c 'CREATE EXTENSION postgis' -c 'CREATE EXTENSION postgis_raster'
export BENCH_DB_SOCKET="$socket"
"$@"
