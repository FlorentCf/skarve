from decimal import Decimal
from pathlib import Path
import tempfile
import unittest

from verify_quotes import ORIGINAL,quotes,rounded,verify


class Quotes(unittest.TestCase):
    def test_rounding(self):
        values=list(map(Decimal,("1.118505","1.081477","1.129293")))
        self.assertTrue(rounded(["1.119","1.081","1.129"],values))
        self.assertFalse(rounded(["1.119","1.082","1.129"],values))
        self.assertTrue(rounded(["1.08","1.13"],values))
        self.assertFalse(rounded(["1.13","1.08"],values))

    def test_no_search_on_verification(self):
        with tempfile.TemporaryDirectory() as d:
            base=Path(d)
            for name in ORIGINAL:
                (base/name).touch()
            document=base/ORIGINAL[0]
            text="[123, 456](data) · one loss 0.41× [0.35, 0.52].\n"
            document.write_text(text)
            self.assertEqual(len(list(quotes(base,ORIGINAL))),1)
            out=base/"data/export"
            out.mkdir(parents=True)
            data='series,case,target,rival,ratio,pointwise\n'
            for case in ("three","thirty"):
                data+=f'test,{case},skarve,example,0.411,"[0.348,0.521]"\n'
            (out/"pairs.csv").write_text(data)
            index=base/"data/intervals.csv"
            saved=('document,line,printed,table,record,field,comparison\n'+
                   f'{document.name},1,"0.41× [0.35, 0.52]",pairs.csv,1,pointwise,'+
                   'series=test case=three target=skarve rival=example\n')
            index.write_text(saved)
            self.assertEqual(verify(base),1)
            for invalid in [saved.replace(",1,pointwise",",2,pointwise"),
                            saved.replace("pairs.csv","../other.csv"),saved.replace("0.41","0.44")]:
                index.write_text(invalid)
                self.assertRaises(ValueError,verify,base)
            index.write_text(saved)
            for invalid in (text*2,"",text.replace("0.35","0.36")):
                document.write_text(invalid)
                self.assertRaises(ValueError,verify,base)

    def test_package_contrasts(self):
        from package_pairs import contrasts
        job=dict(study="dev",worker_receipt="worker",name="dev",run=1,cells=[],source="missing")
        self.assertRaises(ValueError,list,contrasts(dict(job,study="defaults")))
