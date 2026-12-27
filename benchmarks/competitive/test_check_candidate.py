"""Keep the standalone witness consistent with the larger independent probes."""
import json
from pathlib import Path
import struct
import unittest

import check_candidate as cli


def receipt(name):
    return json.loads((Path(__file__).parent/"data/definitions"/(name+".json")).read_bytes())


class CandidateCheck(unittest.TestCase):
    def test_exact_inputs(self):
        for fn,xy in ((cli.contact,cli.ORIGIN),(cli.diamonds,0)):
            raw,zones,_ = fn()
            self.assertEqual(raw[:8],b"II*\x00\x08\x00\x00\x00")
            size, = struct.unpack_from("<H",raw,8)
            tags = {k:v for k,t,n,v in (struct.unpack_from("<HHII",raw,10+12*i) for i in range(size))}
            self.assertEqual(struct.unpack_from("<6d",raw,tags[33922]),(0,0,0,xy,xy+16,0))
            self.assertEqual(struct.unpack_from("<16H",raw,tags[34735])[-1],3857)
            grid = struct.unpack("<256h",raw[tags[273]:])
            self.assertEqual(len({f["properties"]["key"] for f in zones}),len(zones))
            for z in zones:
                ring, = z["geometry"]["coordinates"]
                self.assertEqual(ring[0],ring[-1])
            if fn==cli.contact:
                for j,values in enumerate(((7,7,8192),(-9999,-9999,8192),(7,8192,8192))):
                    off = (11-j)*16+4
                    self.assertEqual(grid[off:off+3],values)
                self.assertEqual([int((z["geometry"]["coordinates"][0][0][0]-xy-6)*2**31)
                                  for z in zones],list(cli.STEPS)*3)
            else:
                self.assertEqual([grid[i] for i in (0,15,240,255)],[8192,500,1,9])

    def test_independent_inputs_and_cli_reproduce_api_results(self):
        result = receipt("cli_check")
        self.assertEqual(result["binary"],receipt("release")["skarve"])
        self.assertEqual(list(cli.problems(result["observed"])),result["failures"])
        self.assertEqual(len(result["failures"]),34)
        contact,table = receipt("contact"),receipt("rank_table")
        for fmt in ("tif","skv"):
            rows = result["observed"]["contact"][fmt]
            for j,label in enumerate(("extreme","masked","rank")):
                for n in cli.STEPS:
                    expected = contact["fixtures"]["shift"]["rows"][label][n]
                    self.assertEqual([rows[f"r{j}_{n}"][k] for k in contact["fields"]],expected)
            for key,actual in result["observed"]["diamonds"][fmt].items():
                w,h,k = map(int,key[1:].split("_"))
                shape = {-1:"short",0:"diamond",1:"tall"}[k]
                i = table["keys"].index(f"{shape}_{w}_{h}")
                self.assertEqual([actual[f] for f in cli.RANKS],table["tables"][fmt+"_combined"][i][:7])

    def test_sound_answers_would_pass_without_loosening_exact_ties(self):
        self.assertEqual(list(cli.diamond_answer("d2_5_0").values()),[1,9,500,8192,9,1,1])
        self.assertEqual(list(cli.diamond_answer("d1_3_-1").values()),[1,9,500,8192,9,1,500])
        self.assertEqual(list(cli.diamond_answer("d1_3_1").values()),[9,500,8192,8192,500,500,1])
        cases = receipt("cli_check")["observed"]
        for fmt in ("tif","skv"):
            for key in cases["diamonds"][fmt]:
                cases["diamonds"][fmt][key] = cli.diamond_answer(key)
            rows = cases["contact"][fmt]
            for j in range(3):
                for n in cli.STEPS:
                    if not n:
                        continue
                    a = rows[f"r{j}_{n}"]
                    a.update(sum=[7,0,4099.5][j]+8192*n*2**-32,
                             count=[1,0,1][j]+n*2**-32,max=8192)
                    a["mean"] = a["sum"]/a["count"]
                    if j:
                        a.update(median=8192)
        self.assertEqual(list(cli.problems(cases)),[])
