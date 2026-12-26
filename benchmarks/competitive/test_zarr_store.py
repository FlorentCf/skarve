"""A common store, independent of which path is under test."""
import json
from pathlib import Path
import tempfile
import unittest
import warnings

import numpy as np
from rasterio.io import MemoryFile
from rasterio.transform import from_origin
import zarr

from zarr_store import LAYOUTS, SOURCE, convert, inventory, preparation, verify


class ZarrStores(unittest.TestCase):
    def test_roundtrip_every_resolution_and_verify_metadata(self):
        with tempfile.TemporaryDirectory() as work, MemoryFile() as f:
            a = np.arange(530*273,dtype="float32").reshape(530,273)
            a[256:,10:40] = -99999
            with f.open(driver="GTiff",width=a.shape[1],height=a.shape[0],count=1,
                        transform=from_origin(42,12,.003,.003),crs="EPSG:4326",
                        nodata=-99999.,dtype=a.dtype) as src:
                src.write(a,1)
                for key,layout in LAYOUTS.items():
                    path=Path(work)/key
                    with warnings.catch_warnings():
                        warnings.filterwarnings("ignore",message="Consolidated metadata is currently.*")
                        convert(src,path,*layout)
                    self.assertEqual(verify(src,path,key),inventory(path))
                    zarr.open_group(path,mode="r+",use_consolidated=False)["data"][10,11]=0.
                    self.assertRaises(ValueError,verify,src,path,key)

    def test_build_price_needs_complete_identical_stores(self):
        import random
        from agreement import REG
        with tempfile.TemporaryDirectory() as t:
            path=Path(t)
            meta=dict(cpus=[4],cpu_ids=[0,1,2,3],layout="shard",store=dict(bytes=20,files=4,sha256="b"*64))
            (path/"host.json").write_text(json.dumps(dict(source=SOURCE["sha256"],cpu_ids=meta["cpu_ids"],cpus=4)))
            records=[]
            for i in [1,2,3]:
                order=list(LAYOUTS)
                random.Random(f"{REG['seed']}/arrays/{i}").shuffle(order)
                records.extend(dict(order=k,rep=i,cpus=4,layout=l,ms=10*i,cpu_ms=7*i,**meta["store"])
                               for k,l in enumerate(order))

            def put(rows):
                (path/"builds.jsonl").write_text("".join(json.dumps(r)+"\n" for r in rows))
            put(records)
            self.assertEqual(preparation(path,meta)["ms"],20.)
            put(records[1:])
            self.assertRaises(ValueError,preparation,path,meta)
            next(r for r in records if r["layout"]=="shard")["sha256"]="d"*64
            put(records)
            self.assertRaises(ValueError,preparation,path,meta)
