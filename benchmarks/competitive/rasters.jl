# Linux benchmark worker. Load the Julia runtime and compile on the warm-up.
import ArchGDAL, GeoDataFrames, JSON, Rasters

function cpu_ns()
    ts = Ref{NTuple{2,Clong}}()
    # CLOCK_PROCESS_CPUTIME_ID counts all threads in this process.
    ccall(:clock_gettime, Cint, (Cint, Ref{NTuple{2,Clong}}), 2, ts) == 0 || error("clock")
    ts[][1]*1_000_000_000 + ts[][2]
end

function metric(file, key)
    for line in eachline(file)
        if startswith(line, key * ":")
            return parse(Int, split(line)[2])
        end
    end
    return nothing
end

function table(gridfile, vectorfile, rule)
    # Force Float64 accumulation for the original Float32 cell values.
    grid = Rasters.Raster(gridfile; lazy=false, dropband=true, missingval=missing)
    zones = GeoDataFrames.read(vectorfile)
    polygons = if hasproperty(zones, :geometry)
        zones.geometry
    elseif hasproperty(zones, :geom)
        zones.geom
    else
        error("Unexpected geometry column")
    end
    sums = Rasters.zonal(x -> sum(Float64, x), grid; of=polygons,
                         boundary=rule, progress=false, threaded=true, emptyval=0.0)
    return (; ids=String.(zones.zone_id), columns=[collect(coalesce.(sums, 0.0))])
end

function measure(gridfile, vectorfile, rule)
    logical = metric("/proc/self/io", "rchar")
    physical = metric("/proc/self/io", "read_bytes")
    cpu = cpu_ns()
    start = time_ns()
    result = table(gridfile, vectorfile, rule)
    elapsed = Float64(time_ns()-start)/1e6
    used = (cpu_ns()-cpu)/1e6
    return (; ok=true, table=result, ms=elapsed, cpu_ms=used, query_ms=Float64[],
            logical_read=metric("/proc/self/io","rchar")-logical,
            physical_read=metric("/proc/self/io","read_bytes")-physical,
            rss_mib=metric("/proc/self/status","VmHWM")/1024)
end

function main()
    rule = Dict("center"=>:center, "touch"=>:touches)[ARGS[1]]
    for _ in eachline(stdin)
        try
            answer = measure(ARGS[2], ARGS[3], rule)
            println(JSON.json(answer))
        catch err
            println(JSON.json((; ok=false, error=first(sprint(showerror,err), 280))))
        end
        flush(stdout)
    end
end

main()
