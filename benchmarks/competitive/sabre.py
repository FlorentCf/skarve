"""Warm local Sabre service. The loopback transport is part of each request."""
from __future__ import annotations

from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import socket
import subprocess
import time

from postgis import backend


@contextmanager
def serve(binary, grids, log, cpus):
    host = "127.0.0.1"
    with socket.socket() as sock:
        sock.bind((host,0))
        port = sock.getsockname()[1]
    command = [binary,"--bind",f"{host}:{port}","--file-root",grids,"--threads",str(cpus)]
    with log.open("ab") as output:
        p = subprocess.Popen(command,env={"RAYON_NUM_THREADS":str(cpus)},stdin=subprocess.DEVNULL,
                             stdout=output,stderr=output)
        try:
            until = time.monotonic()+10
            while time.monotonic()<until:
                if p.poll() is not None:
                    raise RuntimeError(f"Sabre stopped at startup ({p.returncode})")
                try:
                    with socket.create_connection((host,port),.5):
                        break
                except OSError:
                    time.sleep(.025)
            else:
                raise TimeoutError("No Sabre server")
            yield dict(pid=p.pid,port=port)
        finally:
            p.terminate()
            try:
                p.wait(timeout=4)
            except subprocess.TimeoutExpired:
                p.kill()
                p.wait()


def requests_for(raster,features):
    import shapely
    for f in features:
        geom = shapely.geometry.shape(f["geometry"])
        polygon = shapely.to_wkt(geom,rounding_precision=-1)
        if not shapely.equals_exact(geom,shapely.from_wkt(polygon),0):
            raise ValueError("Lossy WKT serialization")
        yield f["properties"]["zone_id"],json.dumps(dict(url="file://"+Path(raster).name,polygon=polygon),
                                                       separators=(",",":")).encode()


def sabre_api(cfg):
    if cfg["crs"]!="EPSG:4326" or cfg["fields"]!=["sum"] or cfg["bands"]!=1:
        raise ValueError("Unsupported service request")
    server = cfg["sabre"]
    if os.sched_getaffinity(server["pid"]) != os.sched_getaffinity(0):
        raise RuntimeError("Client and server CPU budgets differ")
    client = http.client.HTTPConnection("127.0.0.1",server["port"],timeout=60)
    data = json.loads(Path(cfg["geojson"]).read_bytes())
    requests = list(requests_for(cfg["raster"],data["features"]))
    headers = {"Content-Type":"application/json"}
    sent = sum(len(body) for _,body in requests)

    def run():
        ids,values,latency = [],[],[]
        received = 0
        for key,body in requests:
            start = time.perf_counter_ns()
            client.request("QUERY","/query",body=body,headers=headers)
            response = client.getresponse()
            raw = response.read()
            if response.status != 200:
                raise RuntimeError(f"Sabre QUERY status {response.status}")
            reply = json.loads(raw)
            if reply.get("kind") != "polygon":
                raise ValueError("Unexpected Sabre response")
            ids.append(key)
            values.append(reply["sum"])
            latency.append((time.perf_counter_ns()-start)*1e-6)
            received += len(raw)
        run.transfer = dict(service_requests=len(requests),service_request_bytes=sent,service_response_bytes=received)
        return ids,[values],latency

    run.server_counters = lambda:backend(server["pid"])
    return run
